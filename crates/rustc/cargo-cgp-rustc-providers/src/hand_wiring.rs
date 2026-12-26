//! What the decision on a component that is wired by a hand-written impl asks of the compiler.

use cargo_cgp_facts::{HasDefIdType, HasObligationType, HasTyType};
use cargo_cgp_item_names::{CGP_COMPONENT_CRATE, IS_PROVIDER_FOR_TRAIT};
use cargo_cgp_providers::{
    KeyMatcher, KeyMatcherComponent, ProviderForImplFinder, ProviderForImplFinderComponent,
    ProviderRequirementReader, ProviderRequirementReaderComponent, WrittenDelegateReader,
    WrittenDelegateReaderComponent,
};
use cargo_cgp_rustc_handle::{HasTcx, find_cgp_trait, is_cgp_item, trait_ref_outside_binder};
use cargo_cgp_rustc_wiring_entries::impl_delegate_type;
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty};
use rustc_span::def_id::DefId;

/// Reads the type and the key off the requirement's trait reference.
#[cgp_impl(new ReadIsProviderFor)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasObligationType.{Obligation = ty::PolyTraitClause<'tcx>},
    HasTyType.{Ty = Ty<'tcx>},
)]
impl<'tcx> ProviderRequirementReader {
    fn provider_requirement(&self, requirement: Obligation) -> Option<(Ty, Ty)> {
        let tcx = self.tcx();
        let trait_ref = trait_ref_outside_binder(tcx, requirement);
        is_cgp_item(
            tcx,
            trait_ref.def_id,
            IS_PROVIDER_FOR_TRAIT,
            CGP_COMPONENT_CRATE,
        )
        .then(|| {
            let owner = tcx.erase_and_anonymize_regions(trait_ref.self_ty());
            // The arguments of `IsProviderFor` start with `Self` and the component.
            (owner, trait_ref.args.type_at(1))
        })
    }
}

/// Finds the impl by a scan of the impls of `IsProviderFor`.
#[cgp_impl(new SearchProviderForImpls)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> ProviderForImplFinder {
    fn has_provider_for_impl(&self, table: Ty, component: Ty) -> bool {
        let tcx = self.tcx();
        let Some(table_def) = table.ty_adt_def() else {
            return false;
        };
        find_cgp_trait(tcx, IS_PROVIDER_FOR_TRAIT, CGP_COMPONENT_CRATE).is_some_and(|trait_did| {
            tcx.all_impls(trait_did).any(|impl_did| {
                let impl_ref = tcx.impl_trait_ref(impl_did).skip_binder();
                impl_ref
                    .self_ty()
                    .ty_adt_def()
                    .is_some_and(|def| def.did() == table_def.did())
                    && covers_component(impl_ref.args.type_at(1), component)
            })
        })
    }
}

/// Compares the definitions of the two keys.
#[cgp_impl(new CompareKeyDefinitions)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> KeyMatcher {
    fn key_covers(&self, key: Ty, component: Ty) -> bool {
        covers_component(key, component)
    }
}

/// Reads the impl's `Delegate`, when no macro expansion holds the impl.
#[cgp_impl(new ReadUnexpandedImpl)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> WrittenDelegateReader {
    fn written_delegate(&self, impl_did: DefId) -> Option<Ty> {
        let tcx = self.tcx();
        if !impl_did.is_local() || tcx.def_span(impl_did).from_expansion() {
            return None;
        }
        impl_delegate_type(tcx, impl_did).map(|delegate| tcx.erase_and_anonymize_regions(delegate))
    }
}

/// Whether the key of an impl is `component`'s type, or a parameter that stands for every key.
fn covers_component(key: Ty<'_>, component: Ty<'_>) -> bool {
    match (key.kind(), component.kind()) {
        (ty::Adt(key_def, _), ty::Adt(component_def, _)) => key_def.did() == component_def.did(),
        (ty::Param(_), ty::Adt(..)) => true,
        _ => false,
    }
}
