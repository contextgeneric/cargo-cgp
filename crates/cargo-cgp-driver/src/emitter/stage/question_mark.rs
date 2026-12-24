//! The stage for a `?`-operator cascade of a CGP failure already reported.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_signals::is_question_mark_cascade_text;
use cgp::prelude::*;
use rustc_span::Span;

use crate::emitter::core_field::CoreField;
use crate::emitter::pipeline::{
    CanReadDiagnostic, CanReadSpans, HasDiagnosticType, HasReshapeType, Stage, StageComponent,
};

/// Drops a `?`-operator error on an expression where a CGP wiring failure was already reported (a
/// primary span overlapping one of the spans that the core recorded). A cascade that arrives before
/// its failure is buffered as a pending entry, which the flush drops on the same test
/// ([`settle_pending`](crate::emitter::settle_pending)).
///
/// See `cgp-knowledge-base/cargo-cgp/implementation/emitter/dropped-suggestions.md` for why only
/// the `?` cascade is dropped.
#[cgp_impl(new QuestionMarkCascade)]
#[uses(CanReadDiagnostic, CanReadSpans)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span}, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle> {
    fn run_stage(
        &mut self,
        #[implicit(CoreField<Symbol!("cgp_spans")>)] cgp_spans: &Vec<Span>,
        _handle: Option<Handle>,
        diag: &Diagnostic,
    ) -> Option<Claim<Reshape>> {
        if !Self::main_message(diag).is_some_and(is_question_mark_cascade_text) {
            return None;
        }
        Self::primary_spans(diag)
            .iter()
            .any(|span| cgp_spans.iter().any(|seen| seen.overlaps(*span)))
            .then_some(Claim::Drop)
    }
}
