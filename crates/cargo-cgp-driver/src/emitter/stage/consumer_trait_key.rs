//! The stage for a consumer trait written as a wiring key.

use cargo_cgp_error_processing::{Claim, ClassPlan, SpanPolicy, UnresolvedWiringName};
use rustc_errors::DiagInner;
use rustc_errors::codes::E0782;
use rustc_middle::ty::TyCtxt;

use crate::detect;
use crate::emitter::pipeline::Reshape;

/// Reword the `E0782` a consumer trait as a wiring key produces. rustc reports a trait where a type
/// belongs and suggests `dyn`; the reshape names the component the key should be.
pub fn consumer_trait_as_key(tcx: Option<TyCtxt<'_>>, diag: &DiagInner) -> Option<Claim<Reshape>> {
    if diag.code != Some(E0782) {
        return None;
    }
    let name = detect::detect_consumer_trait_as_key(tcx?, diag.span.primary_span()?)?;
    Some(Claim::Take(Reshape::new(
        ClassPlan::unresolved_wiring_name(&UnresolvedWiringName::ConsumerTraitAsKey(name)),
        SpanPolicy::Primary,
    )))
}
