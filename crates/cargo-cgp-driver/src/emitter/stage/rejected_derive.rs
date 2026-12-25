//! The drop of a failure that only restates a rejected `#[derive(CgpData)]`'s error.

use cargo_cgp_leaf::{Resolved, follows_rejected_derive};
use cargo_cgp_rejected_derives::RejectedEnums as _;
use rustc_span::Span;

use crate::resolve::RustcCx;

/// Whether `resolved` only restates the error of a `#[derive(CgpData)]` that rejected a variant:
/// each of its causes is a data trait missing from an enum whose derive failed. `spans` are the
/// derive errors' primary spans, recorded as they arrived. The derive's error then stands alone,
/// since the fix it names removes this failure too.
pub fn restates_rejected_derive(
    cx: Option<RustcCx<'_, '_>>,
    spans: &[Span],
    resolved: &Resolved,
) -> bool {
    let Some(cx) = cx else {
        return false;
    };
    !spans.is_empty() && follows_rejected_derive(&resolved.causes, &cx.rejected_enums(spans))
}
