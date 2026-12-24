//! What the decision on a misused provider of CGP's own asks of the compiler.

use cargo_cgp_facts::{HasDefIdType, HasTyType};
use cargo_cgp_item_names::{
    CGP_COMPONENT_CRATE, CGP_FIELD_CRATE, REDIRECT_LOOKUP_TYPE, USE_DELEGATE_TYPE,
    USE_DISPATCH_TYPE, USE_DYN_TYPE, USE_FIELD_TYPE, USE_FIELDS_TYPE,
};
use cargo_cgp_providers::{CoreProvider, CoreProviderReader, CoreProviderReaderComponent};
use cgp::prelude::*;
use rustc_middle::ty::{self, AdtDef, Ty, TyCtxt};
use rustc_span::def_id::DefId;

use crate::resolve::query::{HasTcx, is_cgp_item};

/// The core providers, each by its name and the crate that defines it.
const CORE_PROVIDERS: [(&str, &str, CoreProvider); 4] = [
    (USE_FIELD_TYPE, CGP_FIELD_CRATE, CoreProvider::UseField),
    (
        USE_DELEGATE_TYPE,
        CGP_COMPONENT_CRATE,
        CoreProvider::UseDelegate,
    ),
    (
        USE_DISPATCH_TYPE,
        CGP_COMPONENT_CRATE,
        CoreProvider::UseDispatch,
    ),
    (USE_DYN_TYPE, CGP_COMPONENT_CRATE, CoreProvider::UseDyn),
];

/// Recognizes a core provider by its definition, wherever a program names it from.
#[cgp_impl(new RecognizeByDefinition)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId}, HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> CoreProviderReader {
    fn core_provider(&self, ty: Ty) -> Option<CoreProvider> {
        let provider = ty.ty_adt_def()?.did();
        CORE_PROVIDERS
            .iter()
            .find(|(name, krate, _)| is_cgp_item(self.tcx(), provider, name, krate))
            .map(|&(_, _, core)| core)
    }

    fn use_fields_for(&self, provider_trait: DefId) -> Option<Ty> {
        let tcx = self.tcx();
        let use_fields = component_type_with_impl(tcx, provider_trait, USE_FIELDS_TYPE)?;
        Some(Ty::new_adt(tcx, use_fields, ty::GenericArgs::empty()))
    }

    fn has_redirect_impl(&self, provider_trait: DefId) -> bool {
        component_type_with_impl(self.tcx(), provider_trait, REDIRECT_LOOKUP_TYPE).is_some()
    }
}

/// The struct `name` of CGP's component crate, when an impl of `provider_trait` is for it.
fn component_type_with_impl<'tcx>(
    tcx: TyCtxt<'tcx>,
    provider_trait: DefId,
    name: &str,
) -> Option<AdtDef<'tcx>> {
    tcx.all_impls(provider_trait).find_map(|impl_did| {
        let impl_self = tcx.impl_trait_ref(impl_did).skip_binder().self_ty();
        impl_self
            .ty_adt_def()
            .filter(|def| is_cgp_item(tcx, def.did(), name, CGP_COMPONENT_CRATE))
    })
}
