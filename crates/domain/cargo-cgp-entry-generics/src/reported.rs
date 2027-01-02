//! The memory of the mistakes in entries' generic parameters that are reported, which the stages
//! share.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasDefIdType;
use cargo_cgp_plan::{CanHelpClass, CanPlanClass};
use cargo_cgp_stage::{HasReshapeType, ReshapeClass, report_once};
use cgp::prelude::*;

use crate::EntryMistake;

/// The mistakes in entries' generic parameters already reported.
#[cgp_auto_getter]
#[use_type(HasDefIdType.DefId)]
pub trait HasReportedEntryMistakes {
    /// The mistakes, each with the impl that its decision found, in the order reported.
    fn reported_entry_mistakes(&mut self) -> &mut Vec<(DefId, EntryMistake)>;
}

/// The claim on a mistake in an entry's generic parameters, which a decision found in the impl
/// `entry`: its reshape, or a drop when the context holds an equal mistake there as reported
/// already. rustc's suggestions to remove the parameter or add it to the context are not the fix,
/// and the caret stays on the parameter alone.
///
/// The impl tells the mistake from an equal one in another entry, such as that of a context with
/// the same name. All the errors on an entry come with one impl, since a decision takes the first
/// of those that declare the parameter, and the impls of the entry declare the same ones.
#[cgp_fn]
#[uses(HasReportedEntryMistakes, CanHelpClass<EntryMistake>, CanPlanClass<EntryMistake>)]
#[use_type(HasReshapeType.Reshape, HasDefIdType.DefId)]
pub fn report_entry_mistake(&mut self, entry: DefId, mistake: EntryMistake) -> Claim<Reshape> {
    let reshape = self.reshape_class(&mistake);
    report_once(self.reported_entry_mistakes(), (entry, mistake), reshape)
}
