//! Tests for the stages of the mistakes in an entry's parameters: their gates, their order, and
//! what they make of the decisions, over a diagnostic, a memory, and a fact context of the test's
//! own.

use std::cell::Cell;

use cargo_cgp_claim::{Claim, FirstTake};
use cargo_cgp_entry_generics::{
    EntryMistake, EntryParametersNotInKey, EntryParametersStage, GenericDefaultImpl,
    GenericDefaultImplStage, LoopKeyStage, LoopKeyWithoutVariable, PlanEntryParametersNotInKey,
    PlanGenericDefaultImpl, PlanLoopKeyWithoutVariable,
};
use cargo_cgp_facts::SpanTypeProviderComponent;
use cargo_cgp_plan::{ClassPlannerComponent, SpanPolicy};
use cargo_cgp_stage::{
    CanRunStage, DiagnosticReaderComponent, DiagnosticTypeProviderComponent, FactCxBuilder,
    FactCxBuilderComponent, Reshape, StageComponent,
};
use cgp::core::component::UseDispatch;
use cgp::prelude::*;

use crate::entry_generics::diag::{ReadTestDiag, TestDiag};
use crate::entry_generics::entry_cx::{
    EntryCx, ProgramImpl, context_entry, in_loop, namespace_entry, program,
};

/// A context that runs the stages, remembers the mistakes, and counts the fact contexts that it
/// builds.
#[derive(HasField)]
struct TestEmitter {
    reported_entry_mistakes: Vec<EntryMistake>,
    built: Cell<usize>,
}

/// Gives the program that the handle holds, which stands for the compiler's.
#[cgp_impl(new CountEntryCx)]
impl<'a> FactCxBuilder<'a, &'static EntryCx> for TestEmitter {
    type FactCx = EntryCx;

    fn fact_cx(&'a self, handle: &'static EntryCx) -> EntryCx {
        self.built.set(self.built.get() + 1);
        handle.clone()
    }
}

delegate_components! {
    TestEmitter {
        open { ClassPlannerComponent };

        DiagnosticTypeProviderComponent: UseType<TestDiag>,
        SpanTypeProviderComponent: UseType<&'static str>,
        DiagnosticReaderComponent: ReadTestDiag,
        FactCxBuilderComponent: CountEntryCx,
        StageComponent:
            FirstTake<Product![LoopKeyStage, GenericDefaultImplStage, EntryParametersStage]>,

        @ClassPlannerComponent.LoopKeyWithoutVariable: PlanLoopKeyWithoutVariable,
        @ClassPlannerComponent.GenericDefaultImpl: PlanGenericDefaultImpl,
        @ClassPlannerComponent.EntryParametersNotInKey: PlanEntryParametersNotInKey,
        @ClassPlannerComponent.EntryMistake: UseDispatch,
    }
}

/// An emitter that has reported nothing.
fn emitter() -> TestEmitter {
    TestEmitter {
        reported_entry_mistakes: Vec::new(),
        built: Cell::new(0),
    }
}

/// The handle of a program with `entry` alone, which can be copied, as the compiler's can.
fn handle(entry: ProgramImpl) -> Option<&'static EntryCx> {
    Some(Box::leak(Box::new(program(vec![entry]))))
}

/// The `E0207` on the parameter `T`.
const UNBOUND: TestDiag = TestDiag {
    code: Some(207),
    caret: Some("T"),
};

/// The header of the reshape that `emitter` makes of [`UNBOUND`] in a program with `entry` alone.
fn report(emitter: &mut TestEmitter, entry: ProgramImpl) -> String {
    let claim: Option<Claim<Reshape<TestEmitter>>> = emitter.run_stage(handle(entry), &UNBOUND);
    let Some(Claim::Take(reshape)) = claim else {
        panic!("the stages reshape the error");
    };
    assert_eq!(reshape.span, SpanPolicy::Primary);
    assert_eq!(reshape.fix, None);
    reshape.plan.header
}

// Property: each stage reports its own mistake over the caret alone.
// Relies on: the tests of the three decisions, and the wording's in `wording.rs`.
#[test]
fn each_mistake_is_reported_by_its_stage() {
    for (entry, code) in [
        (
            in_loop(context_entry(&[], "ShowComponent", "Provider")),
            "[CGP-E017]",
        ),
        (
            namespace_entry(&["T"], "String", "ShowWith<T>"),
            "[CGP-E018]",
        ),
        (
            context_entry(&["T"], "ShowComponent", "ShowWith<T>"),
            "[CGP-E019]",
        ),
        (
            namespace_entry(&["T"], "ShowComponent", "ShowWith<T>"),
            "[CGP-E019]",
        ),
        // An entry of a namespace that never uses its parameter has the form of a registration,
        // whose stage runs first.
        (
            namespace_entry(&["T"], "ShowComponent", "ShowText"),
            "[CGP-E018]",
        ),
    ] {
        let header = report(&mut emitter(), entry.clone());
        assert!(header.starts_with(code), "{entry:?}: {header}");
    }
}

// Property: a diagnostic without the code, a caret, or a handle is left, and no fact is asked about
//   it. One whose parameter no impl declares is left by every stage.
// Concern: a fact may query the compiler, which panics or blocks while an early diagnostic is
//   emitted.
// Handled: each stage builds the fact context after its gate.
#[test]
fn an_error_outside_the_gate_asks_no_fact() {
    let entry = || handle(context_entry(&["T"], "ShowComponent", "ShowWith<T>"));
    let diag = |code, caret| TestDiag { code, caret };
    for (handle, diag, built, why) in [
        (entry(), diag(Some(119), Some("T")), 0, "another code"),
        (entry(), diag(None, Some("T")), 0, "no code"),
        (entry(), diag(Some(207), None), 0, "no caret"),
        (None, UNBOUND, 0, "no handle"),
        (entry(), diag(Some(207), Some("U")), 3, "no such parameter"),
    ] {
        let mut emitter = emitter();
        assert_eq!(emitter.run_stage(handle, &diag), None, "{why}");
        assert_eq!(emitter.built.get(), built, "{why}");
    }
}

// Property: a mistake that the context reported already is dropped, and another one of the same
//   class is not.
// Concern: the compiler reports a parameter once in each impl that the entry gives.
// Handled: the stages share one memory of what they reported.
#[test]
fn a_repeated_mistake_is_dropped() {
    let mut emitter = emitter();
    let entry = |key| context_entry(&["T"], key, "ShowWith<T>");
    report(&mut emitter, entry("ShowComponent"));
    let again = emitter.run_stage(handle(entry("ShowComponent")), &UNBOUND);
    assert_eq!(again, Some(Claim::Drop));
    report(&mut emitter, entry("GreeterComponent"));
}
