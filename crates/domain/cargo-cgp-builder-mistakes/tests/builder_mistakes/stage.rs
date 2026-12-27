//! Tests for the stage of a composite's steps: its gate and what it makes of the decision, over a
//! diagnostic and a fact context of the test's own.

use std::cell::Cell;

use cargo_cgp_builder_mistakes::{
    CompositeStepOutOfOrderStage, HelpCompositeStepOutOfOrder, PlanCompositeStepOutOfOrder,
};
use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{HasSpanType, SpanTypeProviderComponent};
use cargo_cgp_plan::{ClassHelperComponent, ClassPlannerComponent, SpanPolicy};
use cargo_cgp_stage::{
    ArgumentReader, ArgumentReaderComponent, CanRunStage as _, DiagnosticReader,
    DiagnosticReaderComponent, DiagnosticTypeProviderComponent, FactCxBuilder,
    FactCxBuilderComponent, HasDiagnosticType, MessageSearcher, MessageSearcherComponent,
    StageComponent,
};
use cgp::prelude::*;

use crate::builder_mistakes::chain_cx::{CARET, ProgramCx, shop};

/// What the stage reads of a diagnostic.
#[derive(Debug, Clone, Copy)]
struct TestDiag {
    code: Option<u32>,
    /// The message of its one help.
    help: Option<&'static str>,
    /// The argument `ty` of its message.
    ty: Option<&'static str>,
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
impl MessageSearcher {
    fn has_message(diag: &Diagnostic, accepts: &dyn Fn(&str) -> bool) -> bool {
        diag.help.is_some_and(accepts)
    }

    fn has_text(diag: &Diagnostic, accepts: &dyn Fn(&str) -> bool) -> bool {
        diag.help.is_some_and(accepts)
    }
}

#[cgp_impl(ReadTestDiag)]
#[use_type(HasDiagnosticType.{Diagnostic = TestDiag})]
impl ArgumentReader {
    fn argument<'a>(diag: &'a Diagnostic, name: &str) -> Option<&'a str> {
        diag.ty.filter(|_| name == "ty")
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
        [ArgumentReaderComponent, DiagnosticReaderComponent, MessageSearcherComponent]: ReadTestDiag,
        FactCxBuilderComponent: CountProgramCx,
        StageComponent: CompositeStepOutOfOrderStage,
        ClassPlannerComponent: PlanCompositeStepOutOfOrder,
        ClassHelperComponent: HelpCompositeStepOutOfOrder,
    }
}

/// An emitter over `program`.
fn emitter(program: ProgramCx) -> TestEmitter {
    TestEmitter {
        program,
        built: Cell::new(0),
    }
}

/// The error on a call on `self`, a type parameter without a bound.
const UNBOUNDED: TestDiag = TestDiag {
    code: Some(599),
    help: Some("items from traits can only be used if the type parameter is bounded by the trait"),
    ty: Some("printed Self"),
    caret: Some(CARET),
};

// Property: the error on a step that is called too early is reshaped at its caret, also when the
//   call is on a reference, and one with another cause is left.
// Relies on: the decision's tests in `composite_step_decision.rs`.
#[test]
fn a_step_called_too_early_is_reshaped() {
    let mut by_reference = UNBOUNDED;
    by_reference.ty = Some("&mut printed Self");
    let claims = [UNBOUNDED, by_reference].map(|diag| emitter(shop()).run_stage(Some(()), &diag));
    let [Some(Claim::Take(reshape)), Some(Claim::Take(by_reference))] = claims else {
        panic!("the stage takes both errors");
    };
    assert_eq!(by_reference.plan.header, reshape.plan.header);
    assert_eq!(
        reshape.plan.header,
        "[CGP-E072] the builder step `build_database` runs on `printed WithConfig`, the output of \
         `build_config` in the chain that `#[use_builder]` declares"
    );
    assert_eq!(reshape.span, SpanPolicy::Primary);
    let mut by_hand = shop();
    by_hand.composites.clear();
    assert!(emitter(by_hand).run_stage(Some(()), &UNBOUNDED).is_none());
}

// Property: a diagnostic without the code, the text, a receiver, a caret, or a handle is left, and
//   no fact is asked about it.
// Concern: an `E0599` on a variant arrives while the compiler reads an impl, and a query then
//   panics or blocks.
// Handled: the stage builds the fact context after its gate.
#[test]
fn a_failure_outside_the_gate_asks_no_fact() {
    let mut code = UNBOUNDED;
    code.code = Some(277);
    let mut no_code = UNBOUNDED;
    no_code.code = None;
    let mut variant = UNBOUNDED;
    variant.help = Some("there is a variant with a similar name");
    let mut no_help = UNBOUNDED;
    no_help.help = None;
    let mut no_receiver = UNBOUNDED;
    no_receiver.ty = None;
    let mut no_caret = UNBOUNDED;
    no_caret.caret = None;
    for (handle, diag) in [
        (None, UNBOUNDED),
        (Some(()), code),
        (Some(()), no_code),
        (Some(()), variant),
        (Some(()), no_help),
        (Some(()), no_receiver),
        (Some(()), no_caret),
    ] {
        let mut emitter = emitter(shop());
        assert!(emitter.run_stage(handle, &diag).is_none(), "{diag:?}");
        assert_eq!(emitter.built.get(), 0, "{diag:?}");
    }
}
