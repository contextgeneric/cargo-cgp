//! What the decision on the adapters of a wired type asks of the compiler.

use cargo_cgp_facts::{HasDefIdType, HasTraitRefType, HasTyType};
use cargo_cgp_item_names::{CGP_PRELUDE_PATH, CGP_TYPE_CRATE, USE_TYPE_TYPE};
use cargo_cgp_providers::{
    AdapterReader, AdapterReaderComponent, HasProviderSlotType, ProviderSlot, SlotChecker,
    SlotCheckerComponent,
};
use cargo_cgp_rustc_handle::{HasTcx, is_cgp_item};
use cargo_cgp_rustc_import_paths::import_path;
use cargo_cgp_rustc_solver::holds;
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, TyCtxt, Upcast as _};
use rustc_span::def_id::{CRATE_DEF_ID, DefId};

/// Reads the adapters off the impls of the provider trait.
#[cgp_impl(new ReadAdaptingImpls)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> AdapterReader {
    fn adapters_to(&self, provider_trait: DefId) -> Vec<DefId> {
        let tcx = self.tcx();
        tcx.all_impls(provider_trait)
            .filter_map(|impl_did| adapter_of(tcx, impl_did))
            .collect()
    }

    fn is_adapted_by(&self, ty: Ty, adapter: DefId) -> bool {
        ty.ty_adt_def().is_some_and(|def| def.did() == adapter)
    }

    fn is_use_type(&self, adapter: DefId) -> bool {
        is_cgp_item(self.tcx(), adapter, USE_TYPE_TYPE, CGP_TYPE_CRATE)
    }

    fn adapted(&self, adapter: DefId, provider: Ty) -> Ty {
        let tcx = self.tcx();
        Ty::new_adt(tcx, tcx.adt_def(adapter), tcx.mk_args(&[provider.into()]))
    }

    fn adapter_import(&self, adapter: DefId) -> Option<String> {
        import_path(self.tcx(), adapter, CRATE_DEF_ID)
            .filter(|path| !path.starts_with(CGP_PRELUDE_PATH))
    }
}

/// Asks the trait solver about the obligation with the other provider in it.
#[cgp_impl(new AskWithProvider)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>},
    HasProviderSlotType.{open ProviderSlot},
)]
impl<'tcx> SlotChecker {
    fn serves(&self, slot: &ProviderSlot, provider: Ty) -> bool {
        let tcx = self.tcx();
        let mut args = slot.obligation.args.iter().collect::<Vec<_>>();
        args[0] = provider.into();
        let applied = ty::TraitRef::new_from_args(tcx, slot.provider_trait, tcx.mk_args(&args));
        holds(tcx, ty::Binder::dummy(applied).upcast(tcx))
    }
}

/// The adapter that the impl `impl_did` is for: the ADT of its `Self`, when the only generic
/// argument of that type is a type parameter that the impl bounds by a trait.
fn adapter_of(tcx: TyCtxt<'_>, impl_did: DefId) -> Option<DefId> {
    let impl_self = tcx.impl_trait_ref(impl_did).skip_binder().self_ty();
    let ty::Adt(adapter, args) = impl_self.kind() else {
        return None;
    };
    let [arg] = args.as_slice() else {
        return None;
    };
    let param = arg.as_type()?;
    if !matches!(param.kind(), ty::Param(_)) {
        return None;
    }
    // The implicit `Sized` bound every type parameter carries does not make it a provider.
    let sized = tcx.lang_items().sized_trait();
    let bounded = tcx.clauses_of(impl_did).clauses.iter().any(|(clause, _)| {
        clause.as_trait_clause().is_some_and(|bound| {
            let bound = bound.skip_binder();
            bound.self_ty() == param && Some(bound.def_id()) != sized
        })
    });
    bounded.then(|| adapter.did())
}
