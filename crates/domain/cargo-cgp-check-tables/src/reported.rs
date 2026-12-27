//! The memory of the mistakes in check tables that are reported, which the stages share.

use cargo_cgp_claim::Claim;
use cargo_cgp_plan::{CanHelpClass, CanPlanClass};
use cargo_cgp_stage::{HasReshapeType, ReshapeClass, report_once};
use cgp::prelude::*;

use crate::CheckMistake;

/// The mistakes in check tables already reported.
#[cgp_auto_getter]
pub trait HasReportedCheckMistakes {
    /// The mistakes, in the order reported.
    fn reported_check_mistakes(&mut self) -> &mut Vec<CheckMistake>;
}

/// The claim on a mistake in a check table: its reshape, or a drop when the context holds it as
/// reported already.
#[cgp_fn]
#[uses(HasReportedCheckMistakes, CanHelpClass<CheckMistake>, CanPlanClass<CheckMistake>)]
#[use_type(HasReshapeType.Reshape)]
pub fn report_check_mistake(&mut self, mistake: CheckMistake) -> Claim<Reshape> {
    let reshape = self.reshape_class(&mistake);
    report_once(self.reported_check_mistakes(), mistake, reshape)
}
