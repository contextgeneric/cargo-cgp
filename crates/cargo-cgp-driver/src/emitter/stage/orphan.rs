//! The stage for an orphan-rule namespace registration.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_plan::CanPlanClass;
use cargo_cgp_stage::{
    CanReadDiagnostic, HasDiagnosticType, HasFactCx, HasReshapeType, ReshapeOf, Stage,
    StageComponent,
};
use cargo_cgp_wiring_conflicts::{OrphanConflict, mentions_orphan_param_text};
use cgp::prelude::*;

use crate::detect::ClassifyOrphanConflict;

/// Rewords the `E0210` (or its sibling `E0117`) of a crate registering wiring into a foreign
/// namespace keyed on a foreign key. The raw error names the machinery parameter and frames a
/// wiring decision as a bare coherence rule; the reshape names the namespace and the key, keeps the
/// caret on the offending macro alone (its "uncovered type parameter" label no longer applies), and
/// carries the ownership fix. The `E0210`'s text must name the machinery parameter
/// (`__Components__` or `__Table__`) before the impl scan runs; the rarer `E0117`, whose message
/// names none, is left to the typed classifier alone.
#[cgp_impl(new OrphanConflictStage)]
#[uses(CanReadDiagnostic, CanPlanClass<OrphanConflict>)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle>
where
    Self: for<'a> HasFactCx<'a, Handle, FactCx: ClassifyOrphanConflict + HasSpanType<Span = Span>>,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        match Self::code(diag)? {
            117 => {}
            210 if Self::main_message(diag).is_some_and(mentions_orphan_param_text) => {}
            _ => return None,
        }
        let caret = Self::primary_span(diag)?;
        let conflict = self.fact_cx(handle?).classify_orphan_conflict(caret)?;
        Some(Claim::Take(self.reshape_of(&conflict)))
    }
}
