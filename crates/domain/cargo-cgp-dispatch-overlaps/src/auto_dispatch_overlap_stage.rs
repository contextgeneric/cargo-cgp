//! The stage for an impl beside a `#[cgp_auto_dispatch]` trait's blanket impl.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_plan::{CanHelpClass, CanPlanClass};
use cargo_cgp_signals::{conflicting_trait_in_text, conflicting_type_in_text};
use cargo_cgp_stage::{
    CanReadDiagnostic, CanReadSpans, CanSearchMessages, HasDiagnosticType, HasFactCx,
    HasReshapeType, ReshapeClass, Stage, StageComponent,
};
use cgp::prelude::*;

use crate::{
    AutoDispatchOverlap, ClassifyAutoDispatchOverlap, NamedConflict, is_open_conflict_text,
};

/// Rewords the `E0119` between a hand-written impl of a `#[cgp_auto_dispatch]` trait and the
/// macro's blanket impl as `[CGP-E023]`, keeping rustc's two carets. rustc names neither the macro
/// nor a fix. Its notes, for `Nil` or a foreign type, say only that an upstream crate may add a
/// trait. [`ClassifyAutoDispatchOverlap`] looks for the two impls at the carets, so a conflict
/// between two impls the program wrote keeps rustc's error.
#[cgp_impl(new AutoDispatchOverlapStage)]
#[uses(
    CanReadDiagnostic,
    CanSearchMessages,
    CanReadSpans,
    CanHelpClass<AutoDispatchOverlap>,
    CanPlanClass<AutoDispatchOverlap>,
)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle>
where
    Self: for<'a> HasFactCx<
            'a,
            Handle,
            FactCx: ClassifyAutoDispatchOverlap + HasSpanType<Span = Span>,
        >,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(119) {
            return None;
        }
        let message = Self::main_message(diag);
        let conflict = NamedConflict {
            trait_name: message
                .and_then(conflicting_trait_in_text)
                .and_then(|trait_ref| trait_ref.split('<').next()),
            self_ty: message.and_then(conflicting_type_in_text),
            is_open: Self::has_text(diag, &is_open_conflict_text),
        };
        let overlap = self
            .fact_cx(handle?)
            .classify_auto_dispatch_overlap(&Self::labelled_spans(diag), conflict)?;
        Some(Claim::Take(self.reshape_class(&overlap)))
    }
}
