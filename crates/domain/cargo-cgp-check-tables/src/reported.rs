//! The memory of the mistakes in check tables that are reported, which the stages share.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{HasDefIdType, HasSpanType};
use cargo_cgp_plan::{CanHelpClass, CanPlanClass};
use cargo_cgp_stage::{HasReshapeType, ReshapeClass, report_once};
use cgp::prelude::*;

use crate::CheckMistake;

/// The check table that a mistake is in, which tells it from an equal mistake in another table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportedTable<CheckTrait, Place> {
    /// The check trait of the table. Each table has one of its own, and the errors on one entry
    /// share it, also where their places differ.
    CheckTrait(CheckTrait),
    /// The place of the error, for two tables whose check traits share a name. Name resolution
    /// reports it, when the compiler cannot say yet which trait it is.
    Place(Place),
}

/// A mistake in a check table that is reported. An equal one in the same table is its repeat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportedCheck<CheckTrait, Place> {
    /// The table that the mistake is in.
    pub table: ReportedTable<CheckTrait, Place>,
    /// The mistake.
    pub mistake: CheckMistake,
}

/// The mistakes in check tables already reported.
#[cgp_auto_getter]
#[use_type(HasDefIdType.DefId, HasSpanType.Span)]
pub trait HasReportedCheckMistakes {
    /// The mistakes, in the order reported.
    fn reported_check_mistakes(&mut self) -> &mut Vec<ReportedCheck<DefId, Span>>;
}

/// The claim on a mistake in the check table `table`: its reshape, or a drop when the context holds
/// an equal mistake in that table as reported already.
#[cgp_fn]
#[uses(HasReportedCheckMistakes, CanHelpClass<CheckMistake>, CanPlanClass<CheckMistake>)]
#[use_type(HasReshapeType.Reshape, HasDefIdType.DefId, HasSpanType.Span)]
pub fn report_check_mistake(
    &mut self,
    table: ReportedTable<DefId, Span>,
    mistake: CheckMistake,
) -> Claim<Reshape>
where
    Span: PartialEq,
{
    let reshape = self.reshape_class(&mistake);
    let reported = ReportedCheck { table, mistake };
    report_once(self.reported_check_mistakes(), reported, reshape)
}
