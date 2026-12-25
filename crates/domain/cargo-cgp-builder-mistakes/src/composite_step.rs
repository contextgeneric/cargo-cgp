//! The rustc-free model and wording for a composite body that calls its steps out of order
//! (`[CGP-E072]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/builder-mistakes.md`.

use cargo_cgp_plan::{ClassPlan, ClassPlanner, ClassPlannerComponent, SpanPolicy};
use cgp::prelude::*;

use crate::code::COMPOSITE_STEP_OUT_OF_ORDER;

/// A builder step that a `#[cgp_builder]` body calls too early: on an earlier step's output, before
/// that step produces it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompositeStepOutOfOrder {
    /// The method of the step the body calls, such as `build_database`.
    pub step: String,
    /// The type parameter the chain names for the step's input, such as `WithConfig`.
    pub input: String,
    /// The method of the step whose output `input` is, such as `build_config`.
    pub producer: String,
}

/// Word a [`CompositeStepOutOfOrder`] into the `[CGP-E072]` header that replaces the raw `E0599`.
/// The raw message names only a type parameter. The header names the step, its input, and the step
/// that produces the input.
pub fn plan_composite_step_out_of_order(out_of_order: &CompositeStepOutOfOrder) -> String {
    format!(
        "[{COMPOSITE_STEP_OUT_OF_ORDER}] the builder step `{}` runs on `{}`, the output of `{}` in \
         the chain that `#[use_builder]` declares",
        out_of_order.step, out_of_order.input, out_of_order.producer,
    )
}

/// The `help` accompanying the header: call the producing step first, in the chain's order.
pub fn composite_step_out_of_order_help(out_of_order: &CompositeStepOutOfOrder) -> String {
    format!(
        "call `{}` first, as the chain declares",
        out_of_order.producer
    )
}

/// Plans a `#[cgp_builder]` body that calls a step before the step whose output it runs on
/// (`[CGP-E072]`).
#[cgp_impl(new PlanCompositeStepOutOfOrder)]
impl ClassPlanner<CompositeStepOutOfOrder> {
    fn plan_class(&self, class: &CompositeStepOutOfOrder) -> ClassPlan {
        ClassPlan {
            header: plan_composite_step_out_of_order(class),
            notes: Vec::new(),
            helps: vec![composite_step_out_of_order_help(class)],
        }
    }

    fn span_policy(&self, _class: &CompositeStepOutOfOrder) -> SpanPolicy {
        SpanPolicy::Primary
    }
}
