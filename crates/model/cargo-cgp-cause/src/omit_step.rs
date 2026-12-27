//! Leaving a builder step out of a cause's `help`.

use cgp::prelude::*;

/// Leaving a builder step out of the steps that a cause's `help` names.
#[cgp_component(StepOmitter)]
#[prefix(@cargo_cgp.wording in DefaultNamespace)]
#[derive_dispatch]
pub trait CanOmitStep<Cause> {
    /// Leave out the step whose method is `step` where `cause` names the steps that set a field. A
    /// step whose own call fails cannot set the field before it runs. Any other cause is unchanged.
    fn omit_step(&self, #[dispatch] cause: &mut Cause, step: &str);
}
