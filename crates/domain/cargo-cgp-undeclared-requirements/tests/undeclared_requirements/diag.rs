//! A diagnostic of the test's own, for the tests of the stages.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_stage::{
    ArgumentReader, ArgumentReaderComponent, DiagnosticReader, DiagnosticReaderComponent,
    HasDiagnosticType, MessageSearcher, MessageSearcherComponent,
};
use cgp::prelude::*;

/// What the stages read of a diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestDiag {
    pub code: Option<u32>,
    pub message: Option<&'static str>,
    /// The messages of its notes.
    pub notes: Vec<&'static str>,
    pub arguments: Vec<(&'static str, &'static str)>,
    pub caret: Option<ByteRange>,
}

/// Reads a [`TestDiag`].
pub struct ReadTestDiag;

#[cgp_impl(ReadTestDiag)]
#[use_type(HasDiagnosticType.{Diagnostic = TestDiag}, HasSpanType.{Span = ByteRange})]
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
#[use_type(HasDiagnosticType.{Diagnostic = TestDiag})]
impl ArgumentReader {
    fn argument<'a>(diag: &'a Diagnostic, name: &str) -> Option<&'a str> {
        let mut found = diag.arguments.iter().filter(|(of, _)| *of == name);
        found.next().map(|(_, text)| *text)
    }
}

#[cgp_impl(ReadTestDiag)]
#[use_type(HasDiagnosticType.{Diagnostic = TestDiag})]
impl MessageSearcher {
    fn has_message(diag: &Diagnostic, accepts: &dyn Fn(&str) -> bool) -> bool {
        let mut messages = diag.message.iter().chain(&diag.notes);
        messages.any(|text| accepts(text))
    }

    fn has_text(diag: &Diagnostic, accepts: &dyn Fn(&str) -> bool) -> bool {
        let mut messages = diag.message.iter().chain(&diag.notes);
        messages.any(|text| accepts(text))
    }
}
