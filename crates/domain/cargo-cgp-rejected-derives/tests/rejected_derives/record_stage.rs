//! Tests for the stage that records a derive's error, over a diagnostic of the test's own.

use cargo_cgp_facts::{HasSpanType, SpanTypeProviderComponent};
use cargo_cgp_rejected_derives::RecordRejectedVariant;
use cargo_cgp_stage::{
    CanRunStage as _, DiagnosticReader, DiagnosticReaderComponent, DiagnosticTypeProviderComponent,
    HasDiagnosticType, StageComponent,
};
use cgp::prelude::*;

/// What the stage reads of a diagnostic.
#[derive(Clone, Copy)]
struct TestDiag {
    code: Option<u32>,
    message: Option<&'static str>,
    caret: Option<&'static str>,
}

/// Reads a [`TestDiag`].
#[cgp_impl(new ReadTestDiag)]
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

/// A context that holds the memory of the stage.
#[derive(HasField)]
struct TestEmitter {
    rejected_variant_spans: Vec<&'static str>,
}

delegate_components! {
    TestEmitter {
        DiagnosticTypeProviderComponent: UseType<TestDiag>,
        SpanTypeProviderComponent: UseType<&'static str>,
        DiagnosticReaderComponent: ReadTestDiag,
        StageComponent: RecordRejectedVariant,
    }
}

/// The error of the derive at `caret`.
fn rejection(caret: Option<&'static str>) -> TestDiag {
    TestDiag {
        code: None,
        message: Some(
            "the variant `Rect` holds named fields, but a variant holds one unnamed field or none; \
             move the fields into a payload struct, as `Rect(Rect)`",
        ),
        caret,
    }
}

// Property: the caret of each of the derive's errors is recorded, in the order that they arrive,
//   with or without a handle. No diagnostic is claimed, so the next stage sees every one.
// Concern: an error with a code can quote the same sentence.
// Handled: the derive's error has no code, and one with a code is not recorded.
#[test]
fn the_places_of_the_derives_errors_are_recorded() {
    let mut emitter = TestEmitter {
        rejected_variant_spans: Vec::new(),
    };
    let mut coded = rejection(Some("coded"));
    coded.code = Some(277);
    let mut other = rejection(Some("other"));
    other.message = Some("cannot find type `Rect` in this scope");
    let mut wordless = rejection(Some("wordless"));
    wordless.message = None;
    for (handle, diag) in [
        (None, rejection(Some("Rect"))),
        (Some(()), coded),
        (Some(()), other),
        (Some(()), wordless),
        (Some(()), rejection(None)),
        (Some(()), rejection(Some("Line"))),
    ] {
        assert!(emitter.run_stage(handle, &diag).is_none());
    }
    assert_eq!(emitter.rejected_variant_spans, ["Rect", "Line"]);
}
