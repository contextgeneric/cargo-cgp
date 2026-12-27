//! Tests for the stage of a wiring conflict: its gate, and what it makes of the decision, over a
//! diagnostic and a fact context of the test's own.

use std::cell::Cell;

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::SpanTypeProviderComponent;
use cargo_cgp_plan::{ClassHelperComponent, ClassPlannerComponent, NoClassHelp, SpanPolicy};
use cargo_cgp_stage::{
    CanRunStage, DiagnosticReaderComponent, DiagnosticTypeProviderComponent, FactCxBuilder,
    FactCxBuilderComponent, Reshape, SpanReaderComponent, StageComponent,
};
use cargo_cgp_stage_testing::{ReadTestDiag, TestDiag};
use cargo_cgp_wiring_conflicts::{
    DuplicateRedirect, DuplicateWiring, HelpRedirectCollision, MultipleNamespaces,
    OverlappingWiring, PlanDuplicateRedirect, PlanDuplicateWiring, PlanMultipleNamespaces,
    PlanOverlappingWiring, PlanRedirectCollision, RedirectCollision, WiringConflict,
    WiringConflictStage,
};
use cgp::core::component::UseDispatch;
use cgp::prelude::*;

use crate::wiring_conflicts::conflict_cx::ConflictCx;
use crate::wiring_conflicts::fact_cx::{TestSpan, bytes};

/// rustc's messages of the two errors on a key that `App` wires twice, and of one on a namespace.
const DELEGATE: &str = "conflicting implementations of trait \
                        `DelegateComponent<GreeterComponent>` for type `App`";
const PROVIDER_FOR: &str = "conflicting implementations of trait \
                            `IsProviderFor<GreeterComponent, _, _>` for type `App`";
const NAMESPACE: &str = "conflicting implementations of trait `AppNamespace<_>` for type \
                         `GreeterComponent`";

/// A context that runs the stage alone, and counts the fact contexts that it builds.
struct TestEmitter {
    built: Cell<usize>,
}

/// Gives a program that wires one key of `App` twice, and one of `AppNamespace`, over a handle that
/// stands for the compiler's.
#[cgp_impl(new CountConflictCx)]
impl<'a> FactCxBuilder<'a, ()> for TestEmitter {
    type FactCx = ConflictCx;

    fn fact_cx(&'a self, _handle: ()) -> ConflictCx {
        self.built.set(self.built.get() + 1);
        let key = "GreeterComponent";
        let (first, later) = (bytes(10, 20), bytes(30, 40));
        ConflictCx::default()
            .with_entry("one", "App", (key, "GreetHello"), first)
            .with_impl("one twin", "IsProviderFor", "App", first)
            .with_registration("two", "AppNamespace", (key, "GreetHello"), first)
            .with_entry("three", "App", (key, "GreetBye"), later)
            .with_impl("three twin", "IsProviderFor", "App", later)
            .with_registration("four", "AppNamespace", (key, "GreetBye"), later)
    }
}

delegate_components! {
    TestEmitter {
        open { ClassHelperComponent, ClassPlannerComponent };

        DiagnosticTypeProviderComponent: UseType<TestDiag<TestSpan>>,
        SpanTypeProviderComponent: UseType<TestSpan>,
        [DiagnosticReaderComponent, SpanReaderComponent]: ReadTestDiag,
        FactCxBuilderComponent: CountConflictCx,
        StageComponent: WiringConflictStage,

        @ClassPlannerComponent.DuplicateWiring: PlanDuplicateWiring,
        @ClassHelperComponent.DuplicateWiring: NoClassHelp,
        @ClassPlannerComponent.OverlappingWiring: PlanOverlappingWiring,
        @ClassHelperComponent.OverlappingWiring: NoClassHelp,
        @ClassPlannerComponent.MultipleNamespaces: PlanMultipleNamespaces,
        @ClassHelperComponent.MultipleNamespaces: NoClassHelp,
        @ClassPlannerComponent.RedirectCollision: PlanRedirectCollision,
        @ClassHelperComponent.RedirectCollision: HelpRedirectCollision,
        @ClassPlannerComponent.DuplicateRedirect: PlanDuplicateRedirect,
        @ClassHelperComponent.DuplicateRedirect: NoClassHelp,
        @ClassPlannerComponent.WiringConflict: UseDispatch,
        @ClassHelperComponent.WiringConflict: UseDispatch,
    }
}

/// What the stage claims for `diag`, and how many fact contexts it built.
fn run(handle: Option<()>, diag: &TestDiag<TestSpan>) -> (Option<Claim<Reshape>>, usize) {
    let mut emitter = TestEmitter {
        built: Cell::new(0),
    };
    let claim = emitter.run_stage(handle, diag);
    (claim, emitter.built.get())
}

/// The `E0119` with `message` whose caret is on the later entry and whose labels are on both.
fn error(message: &'static str) -> TestDiag<TestSpan> {
    let span = |lo, hi| TestSpan {
        range: bytes(lo, hi),
        from_cgp_macro: true,
        call: 0,
    };
    TestDiag {
        code: Some(119),
        message: Some(message),
        caret: Some(span(30, 40)),
        label_places: vec![span(10, 20)],
        ..TestDiag::default()
    }
}

// Property: of the errors on a key that is wired twice, the stage rewords the one on the entries
//   and keeps both carets, and it drops the one on `IsProviderFor`. An error on a namespace is
//   reworded too.
// Relies on: the decision's tests in `conflict_decision.rs`, and the wording's in `conflicts.rs`.
#[test]
fn an_error_on_a_key_wired_twice_is_reported_once() {
    for (message, subject) in [(DELEGATE, "App"), (NAMESPACE, "AppNamespace")] {
        let (Some(Claim::Take(reshape)), _) = run(Some(()), &error(message)) else {
            panic!("the stage reshapes the error on `{subject}`");
        };
        assert_eq!(
            reshape.plan.header,
            format!(
                "[CGP-E010] conflicting wiring: `{subject}` wires component `GreeterComponent` \
                 twice"
            )
        );
        assert_eq!(reshape.span, SpanPolicy::Keep);
    }
    assert_eq!(run(Some(()), &error(PROVIDER_FOR)).0, Some(Claim::Drop));
}

// Property: a diagnostic without the code, a message, a caret, or a handle is left to the later
//   stages, and no fact is asked about it.
// Concern: a fact may query the compiler, which panics or blocks while an early diagnostic is
//   emitted.
// Handled: the stage builds the fact context after its gate.
#[test]
fn a_diagnostic_outside_the_gate_asks_no_fact() {
    let mut other_code = error(DELEGATE);
    other_code.code = Some(117);
    let mut without_code = error(DELEGATE);
    without_code.code = None;
    let mut without_message = error(DELEGATE);
    without_message.message = None;
    let mut without_caret = error(DELEGATE);
    without_caret.caret = None;
    for (handle, diag, why) in [
        (Some(()), other_code, "another code"),
        (Some(()), without_code, "no code"),
        (Some(()), without_message, "no message"),
        (Some(()), without_caret, "no caret"),
        (None, error(DELEGATE), "no handle"),
    ] {
        assert_eq!(run(handle, &diag), (None, 0), "{why}");
    }
}
