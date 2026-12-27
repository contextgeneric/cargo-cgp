//! The memory of the mistakes in entries' generic parameters that are reported, which the stages
//! share.

use cargo_cgp_claim::Claim;
use cargo_cgp_plan::{CanHelpClass, CanPlanClass};
use cargo_cgp_stage::{HasReshapeType, ReshapeClass, report_once};
use cgp::prelude::*;

use crate::EntryMistake;

/// The mistakes in entries' generic parameters already reported.
#[cgp_auto_getter]
pub trait HasReportedEntryMistakes {
    /// The mistakes, in the order reported.
    fn reported_entry_mistakes(&mut self) -> &mut Vec<EntryMistake>;
}

/// The claim on a mistake in an entry's generic parameters: its reshape, or a drop when the context
/// holds it as reported already. rustc's suggestions to remove the parameter or add it to the
/// context are not the fix, and the caret stays on the parameter alone.
#[cgp_fn]
#[uses(HasReportedEntryMistakes, CanHelpClass<EntryMistake>, CanPlanClass<EntryMistake>)]
#[use_type(HasReshapeType.Reshape)]
pub fn report_entry_mistake(&mut self, mistake: EntryMistake) -> Claim<Reshape> {
    let reshape = self.reshape_class(&mistake);
    report_once(self.reported_entry_mistakes(), mistake, reshape)
}
