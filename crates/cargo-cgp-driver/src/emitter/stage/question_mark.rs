//! The stage for a `?`-operator cascade of a CGP failure already reported.

use cargo_cgp_error_processing::{Claim, is_question_mark_cascade_text};
use cgp::prelude::*;
use rustc_span::Span;

use crate::emitter::pipeline::{
    CanReadDiagnostic, CanReadSpans, HasDiagnosticType, HasReshapeType, HasSpanType, Stage,
    StageComponent,
};

/// The primary spans of every CGP failure the emitter recognized this compilation, which its tails
/// record.
#[cgp_auto_getter]
pub trait HasCgpSpans {
    /// The spans, in the order recorded.
    fn cgp_spans(&self) -> &Vec<Span>;
}

/// Drops a `?`-operator error on an expression where a CGP wiring failure was already reported (a
/// primary span overlapping one of the recorded spans). A cascade that arrives before its failure
/// is buffered as a pending entry, which the flush drops on the same test
/// ([`settle_pending`](crate::emitter::settle_pending)).
///
/// See `cgp-knowledge-base/cargo-cgp/implementation/emitter/dropped-suggestions.md` for why only
/// the `?` cascade is dropped.
#[cgp_impl(new QuestionMarkCascade)]
#[uses(HasCgpSpans, CanReadDiagnostic, CanReadSpans)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span}, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle> {
    fn run_stage(&mut self, _handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if !Self::main_message(diag).is_some_and(is_question_mark_cascade_text) {
            return None;
        }
        Self::primary_spans(diag)
            .iter()
            .any(|span| self.cgp_spans().iter().any(|seen| seen.overlaps(*span)))
            .then_some(Claim::Drop)
    }
}
