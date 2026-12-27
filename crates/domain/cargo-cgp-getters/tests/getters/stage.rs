//! Tests for the stage of the getters: its gate and what it makes of the decision, over a
//! diagnostic and a fact context of the test's own.

use std::cell::Cell;

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{HasSpanType, SpanTypeProviderComponent};
use cargo_cgp_getters::{
    GetterReturnsNonCopyStage, HelpGetterReturnsNonCopy, PlanGetterReturnsNonCopy,
};
use cargo_cgp_plan::{ClassHelperComponent, ClassPlannerComponent, SpanPolicy};
use cargo_cgp_stage::{
    CanRunStage as _, DiagnosticReader, DiagnosticReaderComponent, DiagnosticTypeProviderComponent,
    FactCxBuilder, FactCxBuilderComponent, HasDiagnosticType, MessageSearcher,
    MessageSearcherComponent, StageComponent,
};
use cgp::prelude::*;

use crate::getters::getter_cx::{CARET, ProgramCx, copied};

/// What the stage reads of a diagnostic.
#[derive(Debug, Clone, Copy)]
struct TestDiag {
    code: Option<u32>,
    message: Option<&'static str>,
    note: &'static str,
    caret: Option<&'static str>,
}

/// Reads a [`TestDiag`].
struct ReadTestDiag;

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
#[use_type(HasDiagnosticType.{Diagnostic = TestDiag})]
impl MessageSearcher {
    fn has_message(diag: &Diagnostic, accepts: &dyn Fn(&str) -> bool) -> bool {
        diag.message.is_some_and(accepts) || accepts(diag.note)
    }

    fn has_text(diag: &Diagnostic, accepts: &dyn Fn(&str) -> bool) -> bool {
        diag.message.is_some_and(accepts) || accepts(diag.note)
    }
}

/// A context that runs the stage over one program, and counts the fact contexts that it builds.
#[derive(HasField)]
struct TestEmitter {
    program: ProgramCx,
    built: Cell<usize>,
}

/// Gives the program of the emitter, over a handle that stands for the compiler's.
#[cgp_impl(new CountProgramCx)]
impl<'a> FactCxBuilder<'a, ()> for TestEmitter {
    type FactCx = ProgramCx;

    fn fact_cx(&'a self, _handle: ()) -> ProgramCx {
        self.built.set(self.built.get() + 1);
        self.program.clone()
    }
}

delegate_components! {
    TestEmitter {
        DiagnosticTypeProviderComponent: UseType<TestDiag>,
        SpanTypeProviderComponent: UseType<&'static str>,
        [DiagnosticReaderComponent, MessageSearcherComponent]: ReadTestDiag,
        FactCxBuilderComponent: CountProgramCx,
        StageComponent: GetterReturnsNonCopyStage,
        ClassPlannerComponent: PlanGetterReturnsNonCopy,
        ClassHelperComponent: HelpGetterReturnsNonCopy,
    }
}

/// An emitter over a program with one getter, which returns a `return_ty`.
fn emitter(return_ty: &'static str) -> TestEmitter {
    TestEmitter {
        program: ProgramCx {
            copied: vec![copied("shop::HasName::name", Some(return_ty))],
            copy_types: vec!["u8"],
        },
        built: Cell::new(0),
    }
}

/// The error on a `String` that a getter copies.
const NOT_COPY: TestDiag = TestDiag {
    code: Some(277),
    message: Some("the trait bound `String: Copy` is not satisfied"),
    note: "required by a bound in `copy_value`",
    caret: Some(CARET),
};

// Property: the error on a getter's type is reshaped at its caret, and one that no getter explains
//   is left.
// Relies on: the decision's tests in `getter_copy_decision.rs`.
#[test]
fn an_owned_return_is_reshaped() {
    let claim = emitter("String").run_stage(Some(()), &NOT_COPY);
    let Some(Claim::Take(reshape)) = claim else {
        panic!("the stage takes the error");
    };
    assert_eq!(
        reshape.plan.header,
        "[CGP-E071] the getter `name` returns `written String` by value, and `written String` is \
         not `Copy`"
    );
    assert_eq!(reshape.span, SpanPolicy::Primary);
    assert!(emitter("u8").run_stage(Some(()), &NOT_COPY).is_none());
}

// Property: a diagnostic without the code, the message, the note, a caret, or a handle is left, and
//   no fact is asked about it.
// Concern: the search for the getters walks every body of the crate.
// Handled: the stage builds the fact context after its gate.
#[test]
fn a_failure_outside_the_gate_asks_no_fact() {
    let mut code = NOT_COPY;
    code.code = Some(599);
    let mut no_code = NOT_COPY;
    no_code.code = None;
    let mut message = NOT_COPY;
    message.message = Some("the trait bound `String: Clone` is not satisfied");
    let mut no_message = NOT_COPY;
    no_message.message = None;
    let mut note = NOT_COPY;
    note.note = "required by a bound in `Limits`";
    let mut no_caret = NOT_COPY;
    no_caret.caret = None;
    for (handle, diag) in [
        (None, NOT_COPY),
        (Some(()), code),
        (Some(()), no_code),
        (Some(()), message),
        (Some(()), no_message),
        (Some(()), note),
        (Some(()), no_caret),
    ] {
        let mut emitter = emitter("String");
        assert!(emitter.run_stage(handle, &diag).is_none(), "{diag:?}");
        assert_eq!(emitter.built.get(), 0, "{diag:?}");
    }
}
