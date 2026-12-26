//! Finding the header of a provider's impl by its trait's name or by its provider.

use cargo_cgp_item_names::{CGP_COMPONENT_CRATE, IS_PROVIDER_FOR_TRAIT};
use cargo_cgp_rustc_check_impls::impl_self_ty_span;
use cargo_cgp_rustc_components::provider_blanket_marker;
use cargo_cgp_rustc_handle::{RustcFactTypes, is_cgp_item, same_range};
use cargo_cgp_rustc_impls::local_trait_impls;
use cargo_cgp_wiring_names::ProviderHeader;
use rustc_hir::def::{DefKind, Res};
use rustc_hir::{GenericArg, ItemKind};
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;
use rustc_span::def_id::{DefId, LocalDefId};

/// The local impl of a provider trait whose trait path's last segment is the name at `span`: the
/// header a component key derived there belongs to. A trait that is no provider trait, such as a
/// consumer trait or an ordinary trait named in a `#[cgp_impl]` header, is no such header.
pub fn provider_header_at<'tcx>(
    tcx: TyCtxt<'tcx>,
    span: Span,
) -> Option<ProviderHeader<RustcFactTypes<'tcx>>> {
    local_trait_impls(tcx).find_map(|impl_did| {
        let last = trait_path(tcx, impl_did)?.segments.last()?;
        same_range(last.ident.span, span)
            .then(|| header_of(tcx, impl_did))
            .flatten()
    })
}

/// The header of the first local impl of a provider trait whose `Self` type is written at `span`.
pub fn header_of_provider_at<'tcx>(
    tcx: TyCtxt<'tcx>,
    span: Span,
) -> Option<ProviderHeader<RustcFactTypes<'tcx>>> {
    local_trait_impls(tcx).find_map(|impl_did| {
        same_range(impl_self_ty_span(tcx, impl_did.to_def_id())?, span)
            .then(|| header_of(tcx, impl_did))
            .flatten()
    })
}

/// The key of the `IsProviderFor` impl at the place of the impl `impl_did`, for the same struct.
pub fn marked_key(tcx: TyCtxt<'_>, impl_did: DefId) -> Option<DefId> {
    let provider_of = |found: DefId| {
        let self_ty = tcx.type_of(found).instantiate_identity().skip_norm_wip();
        self_ty.ty_adt_def().map(|provider| provider.did())
    };
    let provider = provider_of(impl_did)?;
    local_trait_impls(tcx).find_map(|found| {
        let found = found.to_def_id();
        let trait_ref = tcx.impl_trait_ref(found).skip_binder();
        let is_beside = is_cgp_item(
            tcx,
            trait_ref.def_id,
            IS_PROVIDER_FOR_TRAIT,
            CGP_COMPONENT_CRATE,
        ) && same_range(tcx.def_span(found), tcx.def_span(impl_did))
            && provider_of(found) == Some(provider);
        let key = is_beside.then(|| trait_ref.args.types().nth(1)).flatten()?;
        key.ty_adt_def().map(|key| key.did())
    })
}

/// The path of the trait that the local impl `impl_did` implements, as the source writes it.
fn trait_path(tcx: TyCtxt<'_>, impl_did: LocalDefId) -> Option<&rustc_hir::Path<'_>> {
    match tcx.hir_expect_item(impl_did).kind {
        ItemKind::Impl(imp) => Some(imp.of_trait?.trait_ref.path),
        _ => None,
    }
}

/// The header of the local impl `impl_did`, or `None` when its trait is no provider trait.
fn header_of<'tcx>(
    tcx: TyCtxt<'tcx>,
    impl_did: LocalDefId,
) -> Option<ProviderHeader<RustcFactTypes<'tcx>>> {
    let path = trait_path(tcx, impl_did)?;
    let last = path.segments.last()?;
    let Res::Def(DefKind::Trait, provider_trait) = path.res else {
        return None;
    };
    let marker = provider_blanket_marker(tcx, provider_trait)?.ty_adt_def()?;
    let args = last.args.map_or(&[][..], |args| args.args);
    Some(ProviderHeader::<RustcFactTypes<'tcx>> {
        impl_did: impl_did.to_def_id(),
        written: last.ident.to_string(),
        args: args.iter().map(|arg| arg_text(tcx, arg)).collect(),
        provider_trait,
        marker: marker.did(),
    })
}

/// The argument `arg` as the source spells it, or `None` when its source is not at hand.
fn arg_text(tcx: TyCtxt<'_>, arg: &GenericArg<'_>) -> Option<String> {
    let span = match arg {
        GenericArg::Type(ty) => ty.span,
        GenericArg::Lifetime(lifetime) => lifetime.ident.span,
        GenericArg::Const(constant) => constant.span,
        GenericArg::Infer(infer) => infer.span,
    };
    tcx.sess.source_map().span_to_snippet(span).ok()
}
