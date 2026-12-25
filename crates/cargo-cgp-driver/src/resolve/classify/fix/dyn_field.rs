//! What the decision on a `UseDyn` field's value asks of the compiler.

use cargo_cgp_bounds::{
    DynProvider, DynProviderReader, DynProviderReaderComponent, DynTraitRecognizer,
    DynTraitRecognizerComponent, HasDynProviderType,
};
use cargo_cgp_facts::{HasDefIdType, HasTraitRefType, HasTyType};
use cargo_cgp_item_names::{AS_DYN_TYPE, CGP_COMPONENT_CRATE, USE_DYN_TYPE};
use cargo_cgp_rustc_handle::{HasTcx, is_cgp_item};
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty};
use rustc_span::def_id::DefId;

/// Recognizes `UseDyn` by its definition, and reads the obligation's arguments.
#[cgp_impl(new ReadUseDynObligation)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>},
    HasDynProviderType.{open DynProvider},
)]
impl<'tcx> DynProviderReader {
    fn dyn_provider(&self, obligation: TraitRef) -> Option<DynProvider> {
        let ty::Adt(provider, args) = obligation.self_ty().kind() else {
            return None;
        };
        if !is_cgp_item(
            self.tcx(),
            provider.did(),
            USE_DYN_TYPE,
            CGP_COMPONENT_CRATE,
        ) {
            return None;
        }
        Some(DynProvider {
            provider_trait: obligation.def_id,
            tag: args.type_at(0),
            // The context is the first type argument after `Self`: a component's lifetime
            // parameters sort ahead of it.
            context: obligation.args.types().nth(1)?,
        })
    }
}

/// Looks for an impl of the trait for `cgp-component`'s `AsDyn<P>`, the value form of every
/// provider.
#[cgp_impl(new SearchAsDynImpl)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>})]
impl<'tcx> DynTraitRecognizer {
    fn is_generated_dyn_trait(&self, bound: TraitRef) -> bool {
        let tcx = self.tcx();
        tcx.all_impls(bound.def_id).any(|impl_did| {
            match tcx.impl_trait_ref(impl_did).skip_binder().self_ty().kind() {
                ty::Adt(def, _) => is_cgp_item(tcx, def.did(), AS_DYN_TYPE, CGP_COMPONENT_CRATE),
                _ => false,
            }
        })
    }
}
