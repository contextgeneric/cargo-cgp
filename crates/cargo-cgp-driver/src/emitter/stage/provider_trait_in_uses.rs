//! The stage for a provider trait named in `#[uses(…)]`.

use cargo_cgp_error_processing::{Claim, ClassPlan};
use rustc_errors::DiagInner;
use rustc_errors::codes::E0107;
use rustc_middle::ty::TyCtxt;

use crate::detect;
use crate::emitter::pipeline::{Reshape, SpanPolicy};

/// Reword the `E0107` that `#[uses(AreaCalculator)]` produces, where a dependency names the
/// provider trait in place of its consumer trait. rustc reports the provider trait one argument
/// short and suggests the generated `__Context__`, or a generic component's parameter; the reshape
/// names the consumer trait to declare and keeps the caret on the trait name.
pub fn provider_trait_in_uses(tcx: Option<TyCtxt<'_>>, diag: &DiagInner) -> Option<Claim<Reshape>> {
    if diag.code != Some(E0107) {
        return None;
    }
    let misuse = detect::detect_provider_trait_in_uses(tcx?, diag.span.primary_span()?)?;
    Some(Claim::Take(Reshape::new(
        ClassPlan::provider_trait_in_uses(&misuse),
        SpanPolicy::Primary,
    )))
}
