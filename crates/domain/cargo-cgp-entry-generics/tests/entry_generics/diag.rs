//! A diagnostic of the test's own, for the tests of the stages.

use cargo_cgp_facts::HasSpanType;
use cargo_cgp_stage::{DiagnosticReader, DiagnosticReaderComponent, HasDiagnosticType};
use cgp::prelude::*;

/// What the stages read of a diagnostic. A place is the name of the parameter declared there.
#[derive(Clone)]
pub struct TestDiag {
    pub code: Option<u32>,
    pub caret: Option<&'static str>,
}

/// Reads a [`TestDiag`].
#[cgp_impl(new ReadTestDiag)]
#[use_type(HasDiagnosticType.{Diagnostic = TestDiag}, HasSpanType.{Span = &'static str})]
impl DiagnosticReader {
    fn code(diag: &Diagnostic) -> Option<u32> {
        diag.code
    }

    fn main_message(_diag: &Diagnostic) -> Option<&str> {
        None
    }

    fn primary_span(diag: &Diagnostic) -> Option<Span> {
        diag.caret
    }
}
