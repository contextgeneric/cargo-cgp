//! Tests for the stage: its gate and what it makes of the decision, over a diagnostic and a fact
//! context of the test's own.

use std::cell::Cell;

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{HasSpanType, SpanTypeProviderComponent};
use cargo_cgp_module_types::{ModuleTypeNotOpenStage, PlanModuleTypeNotOpen};
use cargo_cgp_plan::{ClassPlannerComponent, SpanPolicy};
use cargo_cgp_stage::{
    CanRunStage as _, DiagnosticReader, DiagnosticReaderComponent, DiagnosticTypeProviderComponent,
    FactCxBuilder, FactCxBuilderComponent, HasDiagnosticType, NoteReader, NoteReaderComponent,
    StageComponent,
};
use cgp::prelude::*;

use crate::module_types::program_cx::{ProgramCx, shapes_and_tags, with_types};

/// What the stage reads of a diagnostic.
#[derive(Debug, Clone, Copy)]
struct TestDiag {
    code: Option<u32>,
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

    fn main_message(_diag: &Diagnostic) -> Option<&str> {
        None
    }

    fn primary_span(diag: &Diagnostic) -> Option<Span> {
        diag.caret
    }
}

#[cgp_impl(ReadTestDiag)]
#[use_type(HasDiagnosticType.{Diagnostic = TestDiag})]
impl NoteReader {
    fn notes(diag: &Diagnostic) -> Vec<String> {
        vec!["method defined here".to_owned(), diag.note.to_owned()]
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
        [DiagnosticReaderComponent, NoteReaderComponent]: ReadTestDiag,
        FactCxBuilderComponent: CountProgramCx,
        StageComponent: ModuleTypeNotOpenStage,
        ClassPlannerComponent: PlanModuleTypeNotOpen,
    }
}

/// An emitter over a program with a module of shapes.
fn emitter() -> TestEmitter {
    TestEmitter {
        program: with_types(shapes_and_tags()),
        built: Cell::new(0),
    }
}

/// The error on a `Label` that is not open.
const NOT_OPEN: TestDiag = TestDiag {
    code: Some(308),
    note: "expected associated type `<__Context__ as shapes::HasShapeTypes>::Label`\n              \
           found enum `shapes::__Label<<__Context__ as HasName>::Name>`",
    caret: Some("shape.label"),
};

// Property: the error is reshaped at its caret.
// Relies on: the decision's tests in `not_open_decision.rs`.
#[test]
fn a_type_that_is_not_open_is_reshaped() {
    let Some(Claim::Take(reshape)) = emitter().run_stage(Some(()), &NOT_OPEN) else {
        panic!("the stage takes the error");
    };
    assert_eq!(
        reshape.plan.header,
        "[CGP-E073] the module type `Label` of `HasShapeTypes` is not open here"
    );
    assert_eq!(reshape.span, SpanPolicy::Primary);
    assert_eq!(reshape.fix, None);
}

// Property: a diagnostic without the code, the note, or a handle is left, and no fact is asked
//   about it.
// Concern: every ordinary mismatch is an `E0308`, and the types of the modules are listed from
//   every trait of every crate.
// Handled: the stage builds the fact context only for a note with an associated type.
#[test]
fn a_failure_outside_the_gate_asks_no_fact() {
    let mut ordinary = NOT_OPEN;
    ordinary.note = "expected `u8`\n   found `u16`";
    let mut no_types = NOT_OPEN;
    no_types.note = "arguments to this method are incorrect";
    let mut other_code = NOT_OPEN;
    other_code.code = Some(271);
    let mut no_code = NOT_OPEN;
    no_code.code = None;
    for (handle, diag) in [
        (None, NOT_OPEN),
        (Some(()), ordinary),
        (Some(()), no_types),
        (Some(()), other_code),
        (Some(()), no_code),
    ] {
        let mut emitter = emitter();
        assert!(emitter.run_stage(handle, &diag).is_none(), "{diag:?}");
        assert_eq!(emitter.built.get(), 0, "{diag:?}");
    }
}
