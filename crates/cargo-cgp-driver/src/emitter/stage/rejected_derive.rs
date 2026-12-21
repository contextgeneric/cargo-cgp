//! The drop of a failure that only restates a rejected `#[derive(CgpData)]`'s error.

use cargo_cgp_error_processing::{Resolved, follows_rejected_derive};
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;

use crate::detect;

/// Whether `resolved` only restates the error of a `#[derive(CgpData)]` that rejected a variant:
/// each of its causes is a data trait missing from an enum whose derive failed. `spans` are the
/// derive errors' primary spans, recorded as they arrived. The derive's error then stands alone,
/// since the fix it names removes this failure too.
pub fn restates_rejected_derive(
    tcx: Option<TyCtxt<'_>>,
    spans: &[Span],
    resolved: &Resolved,
) -> bool {
    let Some(tcx) = tcx else {
        return false;
    };
    !spans.is_empty()
        && follows_rejected_derive(&resolved.causes, &detect::rejected_derive_enums(tcx, spans))
}
