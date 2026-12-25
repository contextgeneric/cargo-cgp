//! The types of the program that a use-site failure's spans touch.

use cargo_cgp_rustc_components::is_component_marker;
use cargo_cgp_rustc_wired_types::is_provider_struct;
use rustc_hir::def::DefKind;
use rustc_middle::ty::{Ty, TyCtxt};
use rustc_span::Span;

/// The candidate context types of a use-site failure: every local struct or enum whose definition
/// span contains one of the diagnostic's spans: for an `E0599` method error that includes the
/// "method not found for this struct" span on the receiver's type. Each ADT is returned with
/// identity arguments (so a generic context keeps its generic form). A provider struct that merely
/// shares a span (rustc names it in a "required for … to implement …" note) is excluded, since a
/// provider is never a context. A component marker is excluded too, since its definition sits under
/// the macro's attribute, which the notes point at. The caller then picks the candidate that
/// actually wires a failing component. A span on the ADT's generics is left out too: rustc's
/// "required by a bound in `Holder`" note lands on a bound of `struct Holder<T: Trait>`, which
/// `Holder` asks of what it holds.
pub fn context_candidates_from_spans<'tcx>(tcx: TyCtxt<'tcx>, spans: &[Span]) -> Vec<Ty<'tcx>> {
    let mut candidates = Vec::new();
    for local in tcx.hir_crate_items(()).definitions() {
        let did = local.to_def_id();
        if !matches!(tcx.def_kind(did), DefKind::Struct | DefKind::Enum) {
            continue;
        }
        let def_span = tcx.def_span(did);
        let generics_span = tcx.hir_get_generics(local).map(|generics| generics.span);
        let names_adt = |span: Span| {
            def_span.contains(span) && !generics_span.is_some_and(|inner| inner.contains(span))
        };
        if spans.iter().any(|&span| names_adt(span)) {
            let ty = tcx.type_of(did).instantiate_identity().skip_norm_wip();
            if !is_provider_struct(tcx, ty) && !is_component_marker(tcx, ty) {
                candidates.push(ty);
            }
        }
    }
    candidates
}
