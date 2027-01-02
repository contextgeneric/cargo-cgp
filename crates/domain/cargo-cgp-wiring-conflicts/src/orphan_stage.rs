//! The stage for an orphan-rule namespace registration.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_plan::{CanHelpClass, CanPlanClass};
use cargo_cgp_stage::{
    CanReadDiagnostic, HasDiagnosticType, HasFactCx, HasReshapeType, ReshapeClass, Stage,
    StageComponent,
};
use cgp::prelude::*;

use crate::{ClassifyOrphanConflict, OrphanConflict, mentions_orphan_param_text};

/// Rewords the `E0210` (or its sibling `E0117`) of a crate registering wiring into a foreign
/// namespace keyed on a foreign key. The raw error frames a wiring decision as a bare coherence
/// rule; the reshape names the namespace and the key, keeps the caret without its label (such as
/// "uncovered type parameter", which no longer applies), and carries the ownership fix. The
/// `E0210` of a macro's registration must name the machinery parameter (`__Components__` or
/// `__Table__`) before the impl scan runs. The rarer `E0117`, which an impl written by hand gets,
/// names none, so the decision alone confirms it.
#[cgp_impl(new OrphanConflictStage)]
#[uses(CanReadDiagnostic, CanHelpClass<OrphanConflict>, CanPlanClass<OrphanConflict>)]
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
        Some(Claim::Take(self.reshape_class(&conflict)))
    }
}
