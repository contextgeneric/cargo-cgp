//! A diagnostic of the test's own, for the tests of the stages.

use cargo_cgp_facts::HasSpanType;
use cargo_cgp_stage::{
    DiagnosticReader, DiagnosticReaderComponent, HasDiagnosticType, SpanReader, SpanReaderComponent,
};
use cgp::prelude::*;

use crate::wiring_conflicts::fact_cx::TestSpan;

/// What the stages read of a diagnostic.
pub struct TestDiag {
    pub code: Option<u32>,
    pub message: Option<&'static str>,
    pub caret: Option<TestSpan>,
    /// The labelled spans, which rustc lists with the caret among them.
    pub labels: Vec<TestSpan>,
}

/// Reads a [`TestDiag`].
pub struct ReadTestDiag;

#[cgp_impl(ReadTestDiag)]
#[use_type(HasDiagnosticType.{Diagnostic = TestDiag}, HasSpanType.{Span = TestSpan})]
impl DiagnosticReader {
    fn code(diag: &Diagnostic) -> Option<u32> {
        diag.code
    }

    fn main_message(diag: &Diagnostic) -> Option<&str> {
        diag.message
    }

    fn primary_span(diag: &Diagnostic) -> Option<Span> {
        diag.caret
    }
}

#[cgp_impl(ReadTestDiag)]
#[use_type(HasDiagnosticType.{Diagnostic = TestDiag}, HasSpanType.{Span = TestSpan})]
impl SpanReader {
    fn labelled_spans(diag: &Diagnostic) -> Vec<Span> {
        diag.labels.clone()
    }

    fn primary_spans(diag: &Diagnostic) -> Vec<Span> {
        diag.caret.into_iter().collect()
    }

    fn secondary_span(diag: &Diagnostic) -> Option<Span> {
        let mut labels = diag.labels.iter().copied();
        labels.find(|&label| Some(label) != diag.caret)
    }

    fn all_spans(diag: &Diagnostic) -> Vec<Span> {
        diag.labels.clone()
    }
}
