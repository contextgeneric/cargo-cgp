//! A diagnostic of the test's own, for the tests of the stages.

use cargo_cgp_facts::HasSpanType;
use cargo_cgp_stage::{
    DiagnosticReader, DiagnosticReaderComponent, HasDiagnosticType, MessageSearcher,
    MessageSearcherComponent,
};
use cgp::prelude::*;

use crate::trait_misuse::misuse_cx::At;

/// What the stages read of a diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TestDiag {
    pub code: Option<u32>,
    pub message: Option<&'static str>,
    /// The message of its one note.
    pub note: Option<&'static str>,
    /// The one label.
    pub label: Option<&'static str>,
    pub caret: Option<At>,
}

/// The error `code` with `message` at `caret`.
pub fn error(code: u32, message: &'static str, caret: At) -> TestDiag {
    TestDiag {
        code: Some(code),
        message: Some(message),
        note: None,
        label: None,
        caret: Some(caret),
    }
}

/// Reads a [`TestDiag`].
pub struct ReadTestDiag;

#[cgp_impl(ReadTestDiag)]
#[use_type(HasDiagnosticType.{Diagnostic = TestDiag}, HasSpanType.{Span = At})]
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
impl MessageSearcher {
    fn has_message(diag: &Diagnostic, accepts: &dyn Fn(&str) -> bool) -> bool {
        diag.message.into_iter().chain(diag.note).any(accepts)
    }

    fn has_text(diag: &Diagnostic, accepts: &dyn Fn(&str) -> bool) -> bool {
        let mut messages = diag.message.into_iter().chain(diag.note);
        messages.any(accepts) || diag.label.is_some_and(accepts)
    }
}
