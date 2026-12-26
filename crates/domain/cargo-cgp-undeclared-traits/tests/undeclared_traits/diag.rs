//! A diagnostic of the test's own, for the tests of the stages.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_stage::{
    ArgumentReader, ArgumentReaderComponent, DiagnosticReader, DiagnosticReaderComponent,
    HasDiagnosticType, MessageSearcher, MessageSearcherComponent, SpanReader, SpanReaderComponent,
};
use cgp::prelude::*;

/// What the stages read of a diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TestDiag {
    pub code: Option<u32>,
    pub message: Option<&'static str>,
    /// The message of its one help.
    pub help: Option<&'static str>,
    /// The argument `ty` of its message, when the compiler words it through a message type.
    pub ty: Option<&'static str>,
    pub caret: Option<ByteRange>,
    /// The place of its one note.
    pub note: Option<ByteRange>,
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
        diag.ty.filter(|_| name == "ty")
    }
}

#[cgp_impl(ReadTestDiag)]
#[use_type(HasDiagnosticType.{Diagnostic = TestDiag})]
impl MessageSearcher {
    fn has_message(diag: &Diagnostic, accepts: &dyn Fn(&str) -> bool) -> bool {
        diag.message.into_iter().chain(diag.help).any(accepts)
    }

    fn has_text(diag: &Diagnostic, accepts: &dyn Fn(&str) -> bool) -> bool {
        diag.message.into_iter().chain(diag.help).any(accepts)
    }
}

#[cgp_impl(ReadTestDiag)]
#[use_type(HasDiagnosticType.{Diagnostic = TestDiag}, HasSpanType.{Span = ByteRange})]
impl SpanReader {
    fn labelled_spans(diag: &Diagnostic) -> Vec<Span> {
        diag.caret.into_iter().collect()
    }

    fn primary_spans(diag: &Diagnostic) -> Vec<Span> {
        diag.caret.into_iter().collect()
    }

    fn secondary_span(_diag: &Diagnostic) -> Option<Span> {
        None
    }

    fn all_spans(diag: &Diagnostic) -> Vec<Span> {
        diag.caret.into_iter().chain(diag.note).collect()
    }
}
