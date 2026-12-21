//! Recognizing the enums whose `#[derive(CgpData)]` rejected a variant.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/driver/diagnostic-reshapes.md`.

use rustc_hir::def::DefKind;
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;

/// The names of the local enums whose `#[derive(CgpData)]` failed on a variant, given `spans`, the
/// spans of the derive's rejections.
///
/// Postcondition: each name is a local enum's that holds a variant whose name one of `spans`
/// covers. The derive's error spans the whole variant, while the variant's own span is its name.
pub fn rejected_derive_enums(tcx: TyCtxt<'_>, spans: &[Span]) -> Vec<String> {
    tcx.hir_crate_items(())
        .definitions()
        .filter(|&local| tcx.def_kind(local) == DefKind::Enum)
        .map(|local| local.to_def_id())
        .filter(|&enum_did| {
            tcx.adt_def(enum_did).variants().iter().any(|variant| {
                let name_span = tcx.def_span(variant.def_id);
                spans.iter().any(|&span| span.contains(name_span))
            })
        })
        .map(|enum_did| tcx.item_name(enum_did).to_string())
        .collect()
}
