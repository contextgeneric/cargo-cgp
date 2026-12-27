//! Tests for the stage of a composite's steps: its gate and what it makes of the decision, over a
//! diagnostic and a fact context of the test's own.

use std::cell::Cell;

use cargo_cgp_builder_mistakes::{
    CompositeStepOutOfOrderStage, HelpCompositeStepOutOfOrder, PlanCompositeStepOutOfOrder,
};
use cargo_cgp_claim::Claim;
use cargo_cgp_facts::SpanTypeProviderComponent;
use cargo_cgp_plan::{ClassHelperComponent, ClassPlannerComponent, SpanPolicy};
use cargo_cgp_stage::{
    ArgumentReaderComponent, CanRunStage as _, DiagnosticReaderComponent,
    DiagnosticTypeProviderComponent, FactCxBuilder, FactCxBuilderComponent,
    MessageSearcherComponent, StageComponent,
};
use cargo_cgp_stage_testing::{ReadTestDiag, TestDiag};
use cgp::prelude::*;

use crate::builder_mistakes::chain_cx::{CARET, ProgramCx, shop};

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
        DiagnosticTypeProviderComponent: UseType<TestDiag<&'static str>>,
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
fn unbounded() -> TestDiag<&'static str> {
    TestDiag {
        code: Some(599),
        notes: vec![
            "items from traits can only be used if the type parameter is bounded by the trait",
        ],
        arguments: vec![("ty", "printed Self")],
        caret: Some(CARET),
        ..TestDiag::default()
    }
}

// Property: the error on a step that is called too early is reshaped at its caret, also when the
//   call is on a reference, and one with another cause is left.
// Relies on: the decision's tests in `composite_step_decision.rs`.
#[test]
fn a_step_called_too_early_is_reshaped() {
    let mut by_reference = unbounded();
    by_reference.arguments = vec![("ty", "&mut printed Self")];
    let claims = [unbounded(), by_reference].map(|diag| emitter(shop()).run_stage(Some(()), &diag));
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
    assert!(emitter(by_hand).run_stage(Some(()), &unbounded()).is_none());
}

// Property: a diagnostic without the code, the text, a receiver, a caret, or a handle is left, and
//   no fact is asked about it.
// Concern: an `E0599` on a variant arrives while the compiler reads an impl, and a query then
//   panics or blocks.
// Handled: the stage builds the fact context after its gate.
#[test]
fn a_failure_outside_the_gate_asks_no_fact() {
    let mut code = unbounded();
    code.code = Some(277);
    let mut no_code = unbounded();
    no_code.code = None;
    let mut variant = unbounded();
    variant.notes = vec!["there is a variant with a similar name"];
    let mut no_help = unbounded();
    no_help.notes.clear();
    let mut no_receiver = unbounded();
    no_receiver.arguments.clear();
    let mut no_caret = unbounded();
    no_caret.caret = None;
    for (handle, diag) in [
        (None, unbounded()),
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
