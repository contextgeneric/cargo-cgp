//! Tests for the four stages: their gates and what they make of the decisions, over a diagnostic
//! and a fact context of the test's own.

use std::cell::Cell;

use cargo_cgp_body_mistakes::{
    ErrorCallKind, HelpLogFieldNotLogValue, HelpQuestionMarkOnForeignError, HelpUntypedRaise,
    HelpWrapForeignError, LogFieldNotLogValue, LogFieldNotLogValueStage, PlanLogFieldNotLogValue,
    PlanQuestionMarkOnForeignError, PlanUntypedRaise, PlanWrapForeignError,
    QuestionMarkOnForeignError, QuestionMarkOnForeignErrorStage, UntypedRaise, UntypedRaiseStage,
    WrapForeignError, WrapForeignErrorStage,
};
use cargo_cgp_claim::{Claim, FirstTake};
use cargo_cgp_facts::{HasSpanType, SpanTypeProviderComponent};
use cargo_cgp_plan::{ClassHelperComponent, ClassPlannerComponent, SpanPolicy};
use cargo_cgp_stage::{
    CanRunStage as _, DiagnosticReader, DiagnosticReaderComponent, DiagnosticTypeProviderComponent,
    FactCxBuilder, FactCxBuilderComponent, HasDiagnosticType, StageComponent,
};
use cgp::prelude::*;

use crate::body_mistakes::body_cx::{
    ABSTRACT, CARET, FOREIGN, FUNCTION, HOST, ProgramCx, call, log_call, mark, site,
};

/// What the stages read of a diagnostic.
#[derive(Debug, Clone, Copy)]
struct TestDiag {
    code: Option<u32>,
    message: Option<&'static str>,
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

/// A context that runs the stages over one program, and counts the fact contexts that it builds.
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
        open { ClassHelperComponent, ClassPlannerComponent };

        DiagnosticTypeProviderComponent: UseType<TestDiag>,
        SpanTypeProviderComponent: UseType<&'static str>,
        DiagnosticReaderComponent: ReadTestDiag,
        FactCxBuilderComponent: CountProgramCx,
        StageComponent: FirstTake<Product![
            WrapForeignErrorStage,
            QuestionMarkOnForeignErrorStage,
            UntypedRaiseStage,
            LogFieldNotLogValueStage,
        ]>,

        @ClassPlannerComponent.WrapForeignError: PlanWrapForeignError,
        @ClassHelperComponent.WrapForeignError: HelpWrapForeignError,
        @ClassPlannerComponent.QuestionMarkOnForeignError: PlanQuestionMarkOnForeignError,
        @ClassHelperComponent.QuestionMarkOnForeignError: HelpQuestionMarkOnForeignError,
        @ClassPlannerComponent.UntypedRaise: PlanUntypedRaise,
        @ClassHelperComponent.UntypedRaise: HelpUntypedRaise,
        @ClassPlannerComponent.LogFieldNotLogValue: PlanLogFieldNotLogValue,
        @ClassHelperComponent.LogFieldNotLogValue: HelpLogFieldNotLogValue,
    }
}

/// An emitter over a program with each of the four mistakes at the caret.
fn emitter() -> TestEmitter {
    TestEmitter {
        program: ProgramCx {
            marks: vec![mark(site(Some(HOST)), Some(FOREIGN))],
            calls: vec![
                call(1, ErrorCallKind::UntypedRaise, 12, site(Some(HOST))),
                call(2, ErrorCallKind::Wrap, 12, site(Some(HOST))),
            ],
            matched: vec![(1, FOREIGN), (2, "String")],
            returned: vec![(FUNCTION, ABSTRACT)],
            log_calls: vec![log_call(&[("user", Some("User"))])],
            ..ProgramCx::default()
        },
        built: Cell::new(0),
    }
}

/// The error with `code` and `message` at the caret.
fn error(code: u32, message: &'static str) -> TestDiag {
    TestDiag {
        code: Some(code),
        message: Some(message),
        caret: Some(CARET),
    }
}

/// The error of a `.wrap_error()`, a `?`, an untyped raise, and a log field, in this order, each
/// with the header of its report.
const ERRORS: [(u32, &str, &str); 4] = [
    (
        308,
        "mismatched types",
        "[CGP-E082] `.wrap_error()` wraps the context's abstract `Error`, but this `Result` holds \
         a `written String`",
    ),
    (
        277,
        "`?` couldn't convert the error to `<__Context__ as HasErrorType>::Error`",
        "[CGP-E080] `?` cannot convert a `written ParseIntError` into the context's abstract \
         `Error`",
    ),
    (
        277,
        "the trait bound `__Context__: CanRaiseErrorWithContext<_>` is not satisfied",
        "[CGP-E081] `.raise_error()` raises a source error type that `parse_port` does not declare",
    ),
    (
        277,
        "the trait bound `User: LogValue` is not satisfied",
        "[CGP-E083] the log field `user` has the type `written User`, which is not a `LogValue`",
    ),
];

// Property: each error is reshaped by the stage of its code and message, with the caret kept, when
//   the program has all four mistakes at one place, and is left when the program has none.
// Relies on: the decisions' tests in the modules beside this one.
#[test]
fn each_mistake_is_reshaped_by_its_own_stage() {
    for (code, message, header) in ERRORS {
        let claim = emitter().run_stage(Some(()), &error(code, message));
        let Some(Claim::Take(reshape)) = claim else {
            panic!("`{message}` is taken");
        };
        assert_eq!(reshape.plan.header, header);
        assert_eq!(reshape.span, SpanPolicy::Primary);
        let mut nothing = emitter();
        nothing.program = ProgramCx::default();
        let claim = nothing.run_stage(Some(()), &error(code, message));
        assert!(claim.is_none(), "`{message}` in another program");
    }
}

// Property: a diagnostic of another code, without the message of its mistake, a caret, or the
//   compiler's handle is left, and no fact is asked about it.
// Concern: an `E0277` arrives at any phase after name resolution, and each search goes through
//   every body of the crate.
// Handled: each stage builds the fact context after its gate.
#[test]
fn an_error_outside_the_gates_asks_no_fact() {
    let mut left: Vec<(Option<()>, TestDiag)> = Vec::new();
    for (code, message, _) in ERRORS {
        let diag = error(code, message);
        left.push((None, diag));
        left.push((Some(()), TestDiag { code: None, ..diag }));
        left.push((Some(()), error(599, message)));
        left.push((
            Some(()),
            TestDiag {
                caret: None,
                ..diag
            },
        ));
    }
    // The gate of an `E0308` reads no message.
    let unrelated = error(277, "the trait bound `User: Debug` is not satisfied");
    left.push((Some(()), unrelated));
    left.push((
        Some(()),
        TestDiag {
            message: None,
            ..unrelated
        },
    ));
    for (handle, diag) in left {
        let mut emitter = emitter();
        assert!(emitter.run_stage(handle, &diag).is_none(), "{diag:?}");
        assert_eq!(emitter.built.get(), 0, "{diag:?}");
    }
}
