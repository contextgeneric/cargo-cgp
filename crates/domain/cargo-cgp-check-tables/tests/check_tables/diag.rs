//! A diagnostic of the test's own, for the tests of the stages.

use cargo_cgp_facts::HasSpanType;
use cargo_cgp_stage::{
    ArgumentReader, ArgumentReaderComponent, DiagnosticReader, DiagnosticReaderComponent,
    HasDiagnosticType, SpanReader, SpanReaderComponent,
};
use cgp::prelude::*;

/// What the stages read of a diagnostic. A place is its own name.
#[derive(Clone)]
pub struct TestDiag {
    pub code: Option<u32>,
    pub caret: Option<&'static str>,
    /// The main message.
    pub message: Option<&'static str>,
    /// The place of the label that is not on the caret.
    pub label: Option<&'static str>,
    /// The argument `name` of the message.
    pub name: Option<&'static str>,
}

/// Reads a [`TestDiag`].
pub struct ReadTestDiag;

#[cgp_impl(ReadTestDiag)]
#[use_type(HasDiagnosticType.{Diagnostic = TestDiag}, HasSpanType.{Span = &'static str})]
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
#[use_type(HasDiagnosticType.{Diagnostic = TestDiag}, HasSpanType.{Span = &'static str})]
impl SpanReader {
    fn labelled_spans(diag: &Diagnostic) -> Vec<Span> {
        diag.caret.into_iter().chain(diag.label).collect()
    }

    fn primary_spans(diag: &Diagnostic) -> Vec<Span> {
        diag.caret.into_iter().collect()
    }

    fn secondary_span(diag: &Diagnostic) -> Option<Span> {
        diag.label
    }

    fn all_spans(diag: &Diagnostic) -> Vec<Span> {
        diag.caret.into_iter().chain(diag.label).collect()
    }
}

#[cgp_impl(ReadTestDiag)]
#[use_type(HasDiagnosticType.{Diagnostic = TestDiag})]
impl ArgumentReader {
    fn argument<'a>(diag: &'a Diagnostic, name: &str) -> Option<&'a str> {
        diag.name.filter(|_| name == "name")
    }
}
