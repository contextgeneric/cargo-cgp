//! Finding the header of a provider's impl by its trait's name.

use cargo_cgp_rustc_components::provider_blanket_marker;
use cargo_cgp_rustc_handle::{RustcFactTypes, same_range};
use cargo_cgp_wiring_names::ProviderHeader;
use rustc_hir::def::{DefKind, Res};
use rustc_hir::{GenericArg, ItemKind};
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;

use crate::resolve::query::local_trait_impls;

/// The local impl of a provider trait whose trait path's last segment is the name at `span`: the
/// header a component key derived there belongs to. A trait that is no provider trait, such as a
/// consumer trait or an ordinary trait named in a `#[cgp_impl]` header, is no such header.
pub fn provider_header_at<'tcx>(
    tcx: TyCtxt<'tcx>,
    span: Span,
) -> Option<ProviderHeader<RustcFactTypes<'tcx>>> {
    local_trait_impls(tcx).find_map(|impl_did| {
        let ItemKind::Impl(imp) = tcx.hir_expect_item(impl_did).kind else {
            return None;
        };
        let path = imp.of_trait?.trait_ref.path;
        let last = path.segments.last()?;
        if !same_range(last.ident.span, span) {
            return None;
        }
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
