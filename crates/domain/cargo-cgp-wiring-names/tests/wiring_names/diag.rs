//! A diagnostic of the test's own, for the tests of the stages.

use cargo_cgp_facts::HasSpanType;
use cargo_cgp_stage::{DiagnosticReader, DiagnosticReaderComponent, HasDiagnosticType};
use cgp::prelude::*;

use crate::wiring_names::names_cx::At;

/// What the stages read of a diagnostic.
#[derive(Clone)]
pub struct TestDiag {
    pub code: Option<u32>,
    pub message: Option<&'static str>,
    pub caret: Option<At>,
}

/// Reads a [`TestDiag`].
#[cgp_impl(new ReadTestDiag)]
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
