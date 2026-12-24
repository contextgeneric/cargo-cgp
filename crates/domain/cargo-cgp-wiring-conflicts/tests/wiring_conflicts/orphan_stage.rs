//! Tests for the stage of an orphan registration: its gate, and what it makes of the decision, over
//! a diagnostic and a fact context of the test's own.

use std::cell::Cell;

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{HasSpanType, SpanTypeProviderComponent};
use cargo_cgp_plan::{ClassPlannerComponent, SpanPolicy};
use cargo_cgp_stage::{
    CanRunStage, DiagnosticReader, DiagnosticReaderComponent, DiagnosticTypeProviderComponent,
    FactCxBuilder, FactCxBuilderComponent, HasDiagnosticType, Reshape, StageComponent,
};
use cargo_cgp_wiring_conflicts::{OrphanConflictStage, PlanOrphanConflict};
use cgp::prelude::*;

use crate::wiring_conflicts::fact_cx::{TestFactCx, TestSpan, bytes, registration};

/// rustc's message of the `E0210` on a registration.
const ORPHAN_PARAM: &str =
    "type parameter `__Components__` must be used as an argument to some local type";

/// What the stage reads of a diagnostic.
struct TestDiag {
    code: Option<u32>,
    message: &'static str,
    caret: Option<TestSpan>,
}

/// A context that runs the stage alone, and counts the fact contexts that it builds.
struct TestEmitter {
    facts: TestFactCx,
    built: Cell<usize>,
}

/// Reads a [`TestDiag`].
#[cgp_impl(new ReadTestDiag)]
#[use_type(HasDiagnosticType.{Diagnostic = TestDiag}, HasSpanType.{Span = TestSpan})]
impl DiagnosticReader {
    fn code(diag: &Diagnostic) -> Option<u32> {
        diag.code
    }

    fn main_message(diag: &Diagnostic) -> Option<&str> {
        Some(diag.message)
    }

    fn primary_span(diag: &Diagnostic) -> Option<Span> {
        diag.caret
    }
}

/// Gives the test's facts, over a handle that stands for the compiler's.
#[cgp_impl(new CountFactCx)]
impl<'a> FactCxBuilder<'a, ()> for TestEmitter {
    type FactCx = TestFactCx;

    fn fact_cx(&'a self, _handle: ()) -> TestFactCx {
        self.built.set(self.built.get() + 1);
        self.facts.clone()
    }
}

delegate_components! {
    TestEmitter {
        DiagnosticTypeProviderComponent: UseType<TestDiag>,
        SpanTypeProviderComponent: UseType<TestSpan>,
        DiagnosticReaderComponent: ReadTestDiag,
        FactCxBuilderComponent: CountFactCx,
        ClassPlannerComponent: PlanOrphanConflict,
        StageComponent: OrphanConflictStage,
    }
}

/// What the stage claims, and how many fact contexts it built, for `diag` in a program with one
/// registration at bytes 10 to 20.
fn run(handle: Option<()>, diag: &TestDiag) -> (Option<Claim<Reshape<TestEmitter>>>, usize) {
    let mut emitter = TestEmitter {
        facts: TestFactCx {
            candidates: vec![registration("GreeterComponent", bytes(10, 20))],
        },
        built: Cell::new(0),
    };
    let claim = emitter.run_stage(handle, diag);
    (claim, emitter.built.get())
}

/// An error of `code` and `message` on the bytes from `lo` to `hi`, which no macro generated.
fn error(code: u32, message: &'static str, lo: u32, hi: u32) -> TestDiag {
    TestDiag {
        code: Some(code),
        message,
        caret: Some(TestSpan {
            range: bytes(lo, hi),
            from_cgp_macro: false,
        }),
    }
}

// Property: an `E0210` that names a generated parameter, and an `E0117` of any message, is reshaped
//   over the caret alone when it is about a registration.
// Relies on: the decision's tests in `orphan_decision.rs`, and the wording's in `orphan.rs`.
#[test]
fn an_orphan_error_on_a_registration_is_reshaped() {
    for (code, message) in [(210, ORPHAN_PARAM), (117, "only traits defined here")] {
        let (claim, _) = run(Some(()), &error(code, message, 10, 20));
        let Some(Claim::Take(reshape)) = claim else {
            panic!("the stage reshapes the E0{code}");
        };
        assert_eq!(
            reshape.plan.header,
            "[CGP-E022] cannot register the foreign component `GreeterComponent` into the foreign \
             namespace `AppNamespace`"
        );
        assert_eq!(reshape.span, SpanPolicy::Primary);
        assert_eq!(reshape.fix, None);
    }
}

// Property: a diagnostic that the gate does not admit is left to the later stages, and no fact is
//   asked about it.
// Concern: a fact may query the compiler, which panics or blocks while an early diagnostic is
//   emitted.
// Handled: the stage builds the fact context after its gate.
#[test]
fn a_diagnostic_outside_the_gate_asks_no_fact() {
    let plain = "type parameter `T` must be used as an argument to some local type";
    let mut without_code = error(210, ORPHAN_PARAM, 10, 20);
    without_code.code = None;
    for (diag, why) in [
        (error(210, plain, 10, 20), "an `E0210` on a parameter `T`"),
        (error(119, ORPHAN_PARAM, 10, 20), "another code"),
        (without_code, "no code"),
    ] {
        assert_eq!(run(Some(()), &diag), (None, 0), "{why}");
    }
}

// Property: an admitted diagnostic is left when there is nothing to decide on, a handle or a caret,
//   and when it is about no registration.
#[test]
fn an_admitted_diagnostic_about_no_registration_is_left() {
    let mut without_caret = error(117, "", 10, 20);
    without_caret.caret = None;
    assert_eq!(run(Some(()), &without_caret), (None, 0), "no caret");
    assert_eq!(run(None, &error(117, "", 10, 20)), (None, 0), "no handle");
    assert_eq!(
        run(Some(()), &error(117, "", 50, 60)),
        (None, 1),
        "elsewhere"
    );
}
