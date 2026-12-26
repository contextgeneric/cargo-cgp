//! Finding the header of a provider's impl by its trait's name or by its provider.

use cargo_cgp_item_names::IS_PROVIDER_FOR_TRAIT;
use cargo_cgp_rustc_check_impls::impl_self_ty_span;
use cargo_cgp_rustc_components::provider_blanket_marker;
use cargo_cgp_rustc_handle::{RustcFactTypes, same_range};
use cargo_cgp_rustc_impls::local_trait_impls;
use cargo_cgp_wiring_names::ProviderHeader;
use rustc_hir::def::{DefKind, Res};
use rustc_hir::{GenericArg, ItemKind};
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;
use rustc_span::def_id::{DefId, LocalDefId};

use crate::slot::{keyed_item, trait_key};

/// The local impl of a provider trait whose trait path's last segment is the name at `span`: the
/// header a component key derived there belongs to. A trait that is no provider trait, such as a
/// consumer trait or an ordinary trait named in a `#[cgp_impl]` header, is no such header.
pub fn provider_header_at<'tcx>(
    tcx: TyCtxt<'tcx>,
    span: Span,
) -> Option<ProviderHeader<RustcFactTypes<'tcx>>> {
    header_at(tcx, span, |impl_did| {
        Some(trait_path(tcx, impl_did)?.segments.last()?.ident.span)
    })
}

/// The header of the local impl of a provider trait whose trait's path, without its arguments, is
/// at `span`.
pub fn header_of_path_at<'tcx>(
    tcx: TyCtxt<'tcx>,
    span: Span,
) -> Option<ProviderHeader<RustcFactTypes<'tcx>>> {
    header_at(tcx, span, |impl_did| {
        let segments = trait_path(tcx, impl_did)?.segments;
        Some(segments.first()?.ident.span.to(segments.last()?.ident.span))
    })
}

/// The header of the local impl of a provider trait whose `Self` type is written at `span`.
pub fn header_of_provider_at<'tcx>(
    tcx: TyCtxt<'tcx>,
    span: Span,
) -> Option<ProviderHeader<RustcFactTypes<'tcx>>> {
    header_at(tcx, span, |impl_did| {
        impl_self_ty_span(tcx, impl_did.to_def_id())
    })
}

/// The header of the local impl of a provider trait whose place, as `place_of` gives it, has the
/// bytes of `span`. The calls of one macro write their impls at one place, so an impl whose place
/// has the expansion of `span` comes before one of another call, and then the first of the crate's.
fn header_at<'tcx>(
    tcx: TyCtxt<'tcx>,
    span: Span,
    place_of: impl Fn(LocalDefId) -> Option<Span>,
) -> Option<ProviderHeader<RustcFactTypes<'tcx>>> {
    let headers = local_trait_impls(tcx).filter_map(|impl_did| {
        let place = place_of(impl_did)?;
        let header = same_range(place, span).then(|| header_of(tcx, impl_did))??;
        Some((place.ctxt() != span.ctxt(), header))
    });
    let (_, header) = headers.min_by_key(|(is_of_other_call, _)| *is_of_other_call)?;
    Some(header)
}

/// The key of the `IsProviderFor` impl at the place of the impl `impl_did`, whose macro copies the
/// provider's type. The copy keeps its span, with the expansion of the call that wrote it.
///
/// The key is read from its path and not from the impl's types, since lowering those reports a key
/// that lacks its arguments.
pub fn marked_key(tcx: TyCtxt<'_>, impl_did: DefId) -> Option<DefId> {
    // An incremental compilation marks a span with its item, which differs between the two impls.
    let provider_place = |did| impl_self_ty_span(tcx, did).map(|span| span.with_parent(None));
    let provider = provider_place(impl_did)?;
    local_trait_impls(tcx).find_map(|found| {
        let ItemKind::Impl(imp) = tcx.hir_expect_item(found).kind else {
            return None;
        };
        let key = trait_key(tcx, &imp.of_trait?.trait_ref, IS_PROVIDER_FOR_TRAIT)?;
        let found = found.to_def_id();
        let is_beside = same_range(tcx.def_span(found), tcx.def_span(impl_did))
            && provider_place(found) == Some(provider);
        is_beside.then(|| keyed_item(tcx, key)).flatten()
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

/// The argument `arg` as the source spells it, or `None` when its source is not at hand and for a
/// lifetime that the path leaves out, which the compiler adds.
fn arg_text(tcx: TyCtxt<'_>, arg: &GenericArg<'_>) -> Option<String> {
    let span = match arg {
        GenericArg::Type(ty) => ty.span,
        GenericArg::Lifetime(lifetime) if lifetime.is_implicit() => return None,
        GenericArg::Lifetime(lifetime) => lifetime.ident.span,
        GenericArg::Const(constant) => constant.span,
        GenericArg::Infer(infer) => infer.span,
    };
    tcx.sess.source_map().span_to_snippet(span).ok()
}
