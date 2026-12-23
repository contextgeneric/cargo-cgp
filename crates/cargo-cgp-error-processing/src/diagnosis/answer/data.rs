//! The questions that the causes in extensible data answer.

use cgp::prelude::*;

use crate::diagnosis::cause::{StepOmitter, StepOmitterComponent};
use crate::diagnosis::leaf::FieldsNotSet;

/// Leaves the step out of the steps that set each field a builder does not hold yet.
#[cgp_impl(new OmitUnsetFieldStep)]
impl StepOmitter<FieldsNotSet> {
    fn omit_step(&self, cause: &mut FieldsNotSet, step: &str) {
        cause.steps.without_step(step);
    }
}
