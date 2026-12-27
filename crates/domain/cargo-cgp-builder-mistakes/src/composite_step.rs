//! The rustc-free model and wording for a composite body that calls its steps out of order
//! (`[CGP-E072]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/builder-mistakes.md`.

use cargo_cgp_plan::{
    ClassHelper, ClassHelperComponent, ClassPlan, ClassPlanner, ClassPlannerComponent, SpanPolicy,
};
use cgp::core::component::DefaultImpls1;
use cgp::prelude::*;

use crate::code::COMPOSITE_STEP_OUT_OF_ORDER;

/// A builder step that a `#[cgp_builder]` body calls where the chain does not run it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompositeStepOutOfOrder {
    /// The method of the step that the body calls, such as `build_database`.
    pub step: String,
    /// Where the chain runs the step instead.
    pub place: StepPlace,
}

/// Where a composite's chain runs a step, seen from the call that fails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepPlace {
    /// Later: on the output of a step that the body has not run yet.
    Later {
        /// The type parameter that the chain names for the step's input, such as `WithConfig`.
        input: String,
        /// The method of the step whose output `input` is, such as `build_config`.
        producer: String,
    },
    /// Earlier: the body has run the step before.
    Earlier,
}

/// Plans a `#[cgp_builder]` body that calls a step before the step whose output it runs on, or a
/// second time (`[CGP-E072]`).
///
/// rustc's message names only a type parameter. The header names the step, and either its input
/// with the step that produces it, or that the step has run.
#[cgp_impl(new PlanCompositeStepOutOfOrder)]
#[default_impl(CompositeStepOutOfOrder in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<CompositeStepOutOfOrder> {
    fn plan_class(&self, out_of_order: &CompositeStepOutOfOrder) -> ClassPlan {
        let step = &out_of_order.step;
        let header = match &out_of_order.place {
            StepPlace::Later { input, producer } => format!(
                "[{COMPOSITE_STEP_OUT_OF_ORDER}] the builder step `{step}` runs on `{input}`, the \
                 output of `{producer}` in the chain that `#[use_builder]` declares",
            ),
            StepPlace::Earlier => format!(
                "[{COMPOSITE_STEP_OUT_OF_ORDER}] the builder step `{step}` is called again, after \
                 the chain that `#[use_builder]` declares has run it",
            ),
        };
        ClassPlan {
            header,
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &CompositeStepOutOfOrder) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Helps with a step called out of order: call the producing step first, in the chain's order, or
/// drop the call of a step that has run.
#[cgp_impl(new HelpCompositeStepOutOfOrder)]
#[default_impl(CompositeStepOutOfOrder in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<CompositeStepOutOfOrder> {
    fn class_helps(&self, out_of_order: &CompositeStepOutOfOrder) -> Vec<String> {
        let help = match &out_of_order.place {
            StepPlace::Later { producer, .. } => {
                format!("call `{producer}` first, as the chain declares")
            }
            StepPlace::Earlier => format!("remove this call of `{}`", out_of_order.step),
        };
        vec![help]
    }
}
