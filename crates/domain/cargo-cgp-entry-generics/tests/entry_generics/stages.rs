//! Tests for the stages of the mistakes in an entry's parameters: their gates, their order, and
//! what they make of the decisions, over a diagnostic, a memory, and a fact context of the test's
//! own.

use std::cell::Cell;

use cargo_cgp_claim::{Claim, FirstTake};
use cargo_cgp_entry_generics::{
    EntryMistake, EntryParametersNotInKey, EntryParametersStage, GenericDefaultImpl,
    GenericDefaultImplStage, HelpEntryParametersNotInKey, HelpGenericDefaultImpl,
    HelpLoopKeyWithoutVariable, LoopKeyStage, LoopKeyWithoutVariable, PlanEntryParametersNotInKey,
    PlanGenericDefaultImpl, PlanLoopKeyWithoutVariable,
};
use cargo_cgp_facts::{DefIdTypeProviderComponent, SpanTypeProviderComponent};
use cargo_cgp_plan::{ClassHelperComponent, ClassPlannerComponent, SpanPolicy};
use cargo_cgp_stage::{
    CanRunStage, DiagnosticReaderComponent, DiagnosticTypeProviderComponent, FactCxBuilder,
    FactCxBuilderComponent, Reshape, StageComponent,
};
use cargo_cgp_stage_testing::{ReadTestDiag, TestDiag};
use cgp::core::component::UseDispatch;
use cgp::prelude::*;

use crate::entry_generics::entry_cx::{
    EntryCx, ProgramImpl, context_entry, in_loop, namespace_entry, program, provider_impl,
};

/// A context that runs the stages, remembers the mistakes, and counts the fact contexts that it
/// builds.
#[derive(HasField)]
struct TestEmitter {
    reported_entry_mistakes: Vec<(&'static str, EntryMistake)>,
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
        open { ClassHelperComponent, ClassPlannerComponent };

        DiagnosticTypeProviderComponent: UseType<TestDiag<&'static str>>,
        [DefIdTypeProviderComponent, SpanTypeProviderComponent]: UseType<&'static str>,
        DiagnosticReaderComponent: ReadTestDiag,
        FactCxBuilderComponent: CountEntryCx,
        StageComponent:
            FirstTake<Product![LoopKeyStage, GenericDefaultImplStage, EntryParametersStage]>,

        @ClassPlannerComponent.LoopKeyWithoutVariable: PlanLoopKeyWithoutVariable,
        @ClassHelperComponent.LoopKeyWithoutVariable: HelpLoopKeyWithoutVariable,
        @ClassPlannerComponent.GenericDefaultImpl: PlanGenericDefaultImpl,
        @ClassHelperComponent.GenericDefaultImpl: HelpGenericDefaultImpl,
        @ClassPlannerComponent.EntryParametersNotInKey: PlanEntryParametersNotInKey,
        @ClassHelperComponent.EntryParametersNotInKey: HelpEntryParametersNotInKey,
        @ClassPlannerComponent.EntryMistake: UseDispatch,
        @ClassHelperComponent.EntryMistake: UseDispatch,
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
    handle_of(vec![entry])
}

/// The handle of a program of `impls`.
fn handle_of(impls: Vec<ProgramImpl>) -> Option<&'static EntryCx> {
    Some(Box::leak(Box::new(program(impls))))
}

/// The `E0207` on the parameter `T`.
fn unbound() -> TestDiag<&'static str> {
    TestDiag {
        code: Some(207),
        caret: Some("T"),
        ..TestDiag::default()
    }
}

/// The header of the reshape that `emitter` makes of [`unbound`] in a program of `impls`.
fn report(emitter: &mut TestEmitter, impls: Vec<ProgramImpl>) -> String {
    let claim: Option<Claim<Reshape>> = emitter.run_stage(handle_of(impls), &unbound());
    let Some(Claim::Take(reshape)) = claim else {
        panic!("the stages reshape the error");
    };
    assert_eq!(reshape.span, SpanPolicy::Primary);
    reshape.plan.header
}

// Property: each stage reports its own mistake over the caret alone.
// Relies on: the tests of the three decisions, and the wording's in `wording.rs`.
#[test]
fn each_mistake_is_reported_by_its_stage() {
    // An entry of a namespace has the form of a registration, whose stage runs first. The impl of
    // the provider tells the two apart.
    let in_namespace = |key, provider| namespace_entry(&["T"], key, provider);
    for (impls, code) in [
        (
            vec![in_loop(context_entry(&[], "ShowComponent", "Provider"))],
            "[CGP-E017]",
        ),
        (
            vec![provider_impl(&["T"]), in_namespace("String", "ShowWith<T>")],
            "[CGP-E018]",
        ),
        (
            vec![context_entry(&["T"], "ShowComponent", "ShowWith<T>")],
            "[CGP-E019]",
        ),
        (vec![in_namespace("String", "ShowWith<T>")], "[CGP-E019]"),
        (
            vec![in_namespace("ShowComponent", "ShowText")],
            "[CGP-E019]",
        ),
    ] {
        let header = report(&mut emitter(), impls.clone());
        assert!(header.starts_with(code), "{impls:?}: {header}");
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
    let diag = |code, caret| TestDiag {
        code,
        caret,
        ..TestDiag::default()
    };
    for (handle, diag, built, why) in [
        (entry(), diag(Some(119), Some("T")), 0, "another code"),
        (entry(), diag(None, Some("T")), 0, "no code"),
        (entry(), diag(Some(207), None), 0, "no caret"),
        (None, unbound(), 0, "no handle"),
        (entry(), diag(Some(207), Some("U")), 3, "no such parameter"),
    ] {
        let mut emitter = emitter();
        assert_eq!(emitter.run_stage(handle, &diag), None, "{why}");
        assert_eq!(emitter.built.get(), built, "{why}");
    }
}

// Property: a mistake that the context reported already is dropped, and another one of the same
//   class is not. Neither is an equal one in another entry, which reads alike.
// Concern: the compiler reports a parameter once in each impl that the entry gives.
// Handled: the stages share one memory of what they reported.
// Concern: an entry of another context with the same name lost its error until the first one was
//   fixed.
// Handled: the memory holds the impl of the entry beside the mistake.
#[test]
fn a_repeated_mistake_is_dropped() {
    let mut emitter = emitter();
    let entry = |key| context_entry(&["T"], key, "ShowWith<T>");
    report(&mut emitter, vec![entry("ShowComponent")]);
    let again = emitter.run_stage(handle(entry("ShowComponent")), &unbound());
    assert_eq!(again, Some(Claim::Drop));
    let elsewhere = ProgramImpl {
        name: "the entry of another context",
        ..entry("ShowComponent")
    };
    report(&mut emitter, vec![elsewhere]);
    report(&mut emitter, vec![entry("GreeterComponent")]);
}
