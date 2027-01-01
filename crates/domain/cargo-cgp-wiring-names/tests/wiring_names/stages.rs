//! Tests for the stages of a wiring name: their gates, and what they make of the decisions, over a
//! diagnostic and a fact context of the test's own.

use std::cell::Cell;

use cargo_cgp_claim::{Claim, FirstTake};
use cargo_cgp_facts::{DefIdTypeProviderComponent, SpanTypeProviderComponent};
use cargo_cgp_plan::{ClassHelperComponent, ClassPlannerComponent};
use cargo_cgp_stage::{
    CanRunStage, DiagnosticReaderComponent, DiagnosticTypeProviderComponent, EarlyHeaderReader,
    EarlyHeaderReaderComponent, FactCxBuilder, FactCxBuilderComponent, Stage, StageComponent,
    UnprovableContext, UnprovableRequirement, UnprovableRequirementReader,
    UnprovableRequirementReaderComponent,
};
use cargo_cgp_stage_testing::{ReadTestDiag, TestDiag};
use cargo_cgp_trait_misuse::{FollowsFromMissingMacro, MissingMarkerImpl};
use cargo_cgp_wiring_names::{
    AttributeSource, CgpImplProviderNotDeclared, ComponentNotImported, ComponentNotInModule,
    ComponentPrivate, ConsumerTraitAsKey, ConsumerTraitAsKeyStage, DerivedComponentName,
    DerivedComponentNameStage, EntryKey, HelpCgpImplProviderNotDeclared, HelpComponentNotImported,
    HelpComponentNotInModule, HelpComponentPrivate, HelpConsumerTraitAsKey,
    HelpDerivedComponentName, HelpKeyNamesNoComponent, HelpMisspelledKey, HelpMisspelledTypeName,
    HelpPathTypeNotDeclared, HelpProviderNotDeclared, HelpStatementOnOtherKey, HelpTypeNotImported,
    KeyNamesNoComponent, MisspelledKey, MisspelledTypeName, NameSlot, PathTypeNotDeclared,
    PlanCgpImplProviderNotDeclared, PlanComponentNotImported, PlanComponentNotInModule,
    PlanComponentPrivate, PlanConsumerTraitAsKey, PlanDerivedComponentName,
    PlanKeyNamesNoComponent, PlanMisspelledKey, PlanMisspelledTypeName, PlanPathTypeNotDeclared,
    PlanProviderNotDeclared, PlanStatementOnOtherKey, PlanTypeNotImported, ProviderHeader,
    ProviderNotDeclared, StatementKey, StatementOnOtherKey, StatementOnOtherKeyStage,
    TypeNotImported, UnresolvedWiringName, UnresolvedWiringOverflowStage,
};
use cgp::core::component::UseDispatch;
use cgp::prelude::*;

use crate::wiring_names::names_cx::{At, GREETER, NamesCx, program};

/// A context that runs the stages, and counts the fact contexts that it builds and the times that
/// it copies its requirements.
#[derive(HasField, Default)]
struct TestEmitter {
    unprovable: Vec<UnprovableRequirement>,
    early_headers: Vec<&'static str>,
    reported_headers: Vec<&'static str>,
    missing_marker_impls: Vec<MissingMarkerImpl>,
    built: Cell<usize>,
    copied: Cell<usize>,
}

/// Gives the program that the handle holds, which stands for the compiler's.
#[cgp_impl(new CountNamesCx)]
impl<'a> FactCxBuilder<'a, &'static NamesCx> for TestEmitter {
    type FactCx = NamesCx;

    fn fact_cx(&'a self, handle: &'static NamesCx) -> NamesCx {
        self.built.set(self.built.get() + 1);
        handle.clone()
    }
}

/// Gives the requirements that the context holds.
#[cgp_impl(new CopyRequirements)]
impl UnprovableRequirementReader for TestEmitter {
    fn unprovable_requirements(&self) -> Vec<UnprovableRequirement> {
        self.copied.set(self.copied.get() + 1);
        self.unprovable.clone()
    }
}

/// Gives the headers that the context holds.
#[cgp_impl(new CopyHeaders)]
#[use_type(cargo_cgp_facts::HasDefIdType.{DefId = &'static str})]
impl EarlyHeaderReader for TestEmitter {
    fn early_headers(&self) -> Vec<DefId> {
        self.early_headers.clone()
    }
}

delegate_components! {
    TestEmitter {
        open { ClassHelperComponent, ClassPlannerComponent };

        DiagnosticTypeProviderComponent: UseType<TestDiag<At>>,
        DefIdTypeProviderComponent: UseType<&'static str>,
        SpanTypeProviderComponent: UseType<At>,
        DiagnosticReaderComponent: ReadTestDiag,
        FactCxBuilderComponent: CountNamesCx,
        UnprovableRequirementReaderComponent: CopyRequirements,
        EarlyHeaderReaderComponent: CopyHeaders,
        StageComponent: FirstTake<Product![
            DerivedComponentNameStage,
            UnresolvedWiringOverflowStage,
            StatementOnOtherKeyStage,
            ConsumerTraitAsKeyStage,
        ]>,

        @ClassPlannerComponent.UnresolvedWiringName: UseDispatch,
        @ClassHelperComponent.UnresolvedWiringName: UseDispatch,
        @ClassPlannerComponent.ConsumerTraitAsKey: PlanConsumerTraitAsKey,
        @ClassHelperComponent.ConsumerTraitAsKey: HelpConsumerTraitAsKey,
        @ClassPlannerComponent.StatementOnOtherKey: PlanStatementOnOtherKey,
        @ClassHelperComponent.StatementOnOtherKey: HelpStatementOnOtherKey,
        @ClassPlannerComponent.ComponentNotImported: PlanComponentNotImported,
        @ClassPlannerComponent.TypeNotImported: PlanTypeNotImported,
        @ClassPlannerComponent.MisspelledTypeName: PlanMisspelledTypeName,
        @ClassHelperComponent.ComponentNotImported: HelpComponentNotImported,
        @ClassHelperComponent.TypeNotImported: HelpTypeNotImported,
        @ClassHelperComponent.MisspelledTypeName: HelpMisspelledTypeName,
        @ClassPlannerComponent.ComponentNotInModule: PlanComponentNotInModule,
        @ClassHelperComponent.ComponentNotInModule: HelpComponentNotInModule,
        @ClassPlannerComponent.ComponentPrivate: PlanComponentPrivate,
        @ClassHelperComponent.ComponentPrivate: HelpComponentPrivate,
        @ClassPlannerComponent.DerivedComponentName: PlanDerivedComponentName,
        @ClassHelperComponent.DerivedComponentName: HelpDerivedComponentName,
        @ClassPlannerComponent.KeyNamesNoComponent: PlanKeyNamesNoComponent,
        @ClassHelperComponent.KeyNamesNoComponent: HelpKeyNamesNoComponent,
        @ClassPlannerComponent.MisspelledKey: PlanMisspelledKey,
        @ClassHelperComponent.MisspelledKey: HelpMisspelledKey,
        @ClassPlannerComponent.ProviderNotDeclared: PlanProviderNotDeclared,
        @ClassHelperComponent.ProviderNotDeclared: HelpProviderNotDeclared,
        @ClassPlannerComponent.CgpImplProviderNotDeclared: PlanCgpImplProviderNotDeclared,
        @ClassHelperComponent.CgpImplProviderNotDeclared: HelpCgpImplProviderNotDeclared,
        @ClassPlannerComponent.PathTypeNotDeclared: PlanPathTypeNotDeclared,
        @ClassHelperComponent.PathTypeNotDeclared: HelpPathTypeNotDeclared,
    }
}

/// Where the errors of the tests are.
const CARET: At = At(10, "Greeter");

/// The handle of a program with a key at the caret that names a consumer trait, and a header there
/// whose component's key takes a parameter, under an attribute that `before` ends.
fn handle(before: &str) -> Option<&'static NamesCx> {
    let key = EntryKey::<NamesCx> {
        item: None,
        trait_did: Some(GREETER.consumer),
    };
    let header = ProviderHeader::<NamesCx> {
        impl_did: "GreetHello",
        written: "Greeter".to_owned(),
        args: vec![Some("__Context__".to_owned()), Some("u32".to_owned())],
        provider_trait: GREETER.provider_trait,
        marker: GREETER.marker,
    };
    let slot = NameSlot::<NamesCx>::Key {
        key,
        impl_did: "Person",
    };
    Some(Box::leak(Box::new(NamesCx {
        slots: vec![(CARET, slot)],
        headers: vec![(CARET, header.clone())],
        provider_headers: vec![(CARET, header)],
        params: vec![
            (GREETER.marker, vec!["T"]),
            (GREETER.provider_trait, vec!["Context", "T"]),
        ],
        attribute: Some(AttributeSource::AboveImpl {
            before: before.to_owned(),
        }),
        ..program(&[GREETER])
    })))
}

/// The diagnostic with `code` and `message` at the caret.
fn diag(code: u32, message: &'static str) -> TestDiag<At> {
    TestDiag {
        code: Some(code),
        message: Some(message),
        caret: Some(CARET),
        ..TestDiag::default()
    }
}

const MISSING_GENERICS: &str = "missing generics for struct `GreeterComponent`";
const UNMARKED: &str = "the trait bound `GreetHello: IsProviderFor<GreeterComponent<u32>, C>` is \
                        not satisfied";
const OVERFLOW: &str = "overflow evaluating the requirement `Person: CanGreet<u32>`";

// Property: each stage reports its own mistake.
// Relies on: the tests of the decisions, and the wording's in `wording.rs`.
#[test]
fn each_mistake_is_reported_by_its_stage() {
    let header_of = |diag: &TestDiag<At>, before: &str| {
        let claim = TestEmitter::default().run_stage(handle(before), diag);
        match claim {
            Some(Claim::Take(reshape)) => reshape,
            _ => panic!("the stages reshape the error"),
        }
    };
    let key = header_of(&diag(782, "expected a type, found a trait"), "");
    assert!(key.plan.header.starts_with("[CGP-E040]"));

    let derived = header_of(&diag(107, MISSING_GENERICS), "#[cgp_provider]\n");
    assert!(derived.plan.header.starts_with("[CGP-E070]"));
    assert_eq!(derived.helps.len(), 1);

    let mut cx = handle("#[cgp_provider]\n").expect("a handle").clone();
    cx.marked = vec![("GreetHello", "here::GreeterComponent")];
    cx.private = vec![(GREETER.marker, "shop")];
    let of_private = Some(&*Box::leak(Box::new(cx)));
    let claim = TestEmitter::default().run_stage(of_private, &diag(277, UNMARKED));
    let Some(Claim::Take(private)) = claim else {
        panic!("the stage reshapes the error on a private key");
    };
    assert!(private.plan.header.starts_with("[CGP-E041]"));
    assert_eq!(private.helps.len(), 1);
}

// Property: on the key of a statement that names another type, the error of the statement's own
//   bound is reported, and any other `E0277` is dropped. An `E0782` is about the key as well.
//   Another code is left, and asks no fact.
// Relies on: the tests of the decision in `statement_key.rs`.
#[test]
fn an_error_on_a_wrong_statement_key_is_claimed_by_its_code() {
    const GUARD: &str = "`Label` is not the key of an abstract type";
    const CHECK: &str = "the trait bound `App: CanUseComponent<Label>` is not satisfied";
    let key = StatementKey::<NamesCx>::OtherType {
        ty: "Label",
        name: None,
        impl_did: "App",
    };
    let handle: &'static NamesCx = Box::leak(Box::new(NamesCx {
        statements: vec![(CARET, key)],
        ..program(&[])
    }));
    for (code, message, expected, built) in [
        (277, GUARD, "[CGP-E063]", 1),
        (782, "expected a type, found a trait", "[CGP-E063]", 1),
        (277, CHECK, "dropped", 1),
        (425, GUARD, "left", 0),
    ] {
        let mut emitter = TestEmitter::default();
        let outcome = match StatementOnOtherKeyStage::run_stage(
            &mut emitter,
            Some(handle),
            &diag(code, message),
        ) {
            Some(Claim::Take(reshape)) => reshape.plan.header,
            Some(Claim::Drop) => "dropped".to_owned(),
            None => "left".to_owned(),
        };
        assert!(outcome.starts_with(expected), "E0{code}: {outcome}");
        assert_eq!(emitter.built.get(), built, "E0{code}");
    }
}

// Property: of the two errors on one header, the first is reworded and the second dropped, in
//   either order. An error on the header of another impl is reworded too. Both errors are dropped
//   on a header that a pass before the analysis reported.
#[test]
fn a_header_is_reported_once() {
    let marked = |impl_did| {
        let mut cx = handle("#[cgp_provider]\n").expect("a handle").clone();
        cx.marked = vec![(impl_did, "here::GreeterComponent")];
        for (_, header) in cx.headers.iter_mut().chain(&mut cx.provider_headers) {
            header.impl_did = impl_did;
        }
        Some(&*Box::leak(Box::new(cx)))
    };
    let errors = [diag(107, MISSING_GENERICS), diag(277, UNMARKED)];
    for (first, second) in [(&errors[0], &errors[1]), (&errors[1], &errors[0])] {
        let mut emitter = TestEmitter::default();
        let claim = emitter.run_stage(marked("GreetHello"), first);
        assert!(matches!(claim, Some(Claim::Take(_))));
        let again = emitter.run_stage(marked("GreetHello"), second);
        assert_eq!(again, Some(Claim::Drop));
        let other = emitter.run_stage(marked("GreetBye"), second);
        assert!(matches!(other, Some(Claim::Take(_))));

        let mut emitter = TestEmitter {
            early_headers: vec!["GreetHello"],
            ..TestEmitter::default()
        };
        let claim = emitter.run_stage(marked("GreetHello"), first);
        assert_eq!(claim, Some(Claim::Drop));
        let other = emitter.run_stage(marked("GreetBye"), first);
        assert!(matches!(other, Some(Claim::Take(_))));
    }
}

// Property: once the error on a header names the marker that its provider lacks, collected or
//   reported, a failure elsewhere on that marker is known to follow from it, for any parameters of
//   the header's impl. One for another component is not, and an `E0107` alone names no marker.
#[test]
fn a_check_behind_a_reported_header_is_known() {
    const OF_APP: &str = "the trait bound `GreetHello: IsProviderFor<GreeterComponent<u32>, App>` \
                          is not satisfied";
    const OF_RUNNER: &str = "the trait bound `GreetHello: IsProviderFor<RunnerComponent, App>` is \
                             not satisfied";
    let program = || {
        let mut cx = handle("#[cgp_provider]\n").expect("a handle").clone();
        cx.marked = vec![("GreetHello", "here::GreeterComponent")];
        cx.params.push(("GreetHello", vec!["C"]));
        Some(&*Box::leak(Box::new(cx)))
    };
    let mut collected = TestEmitter::default();
    assert!(!collected.follows_from_missing_macro(OF_APP), "at first");
    collected.collect_stage(program(), &diag(107, MISSING_GENERICS));
    assert!(!collected.follows_from_missing_macro(OF_APP), "no marker");
    collected.collect_stage(program(), &diag(277, UNMARKED));
    let mut reported = TestEmitter::default();
    let claim = reported.run_stage(program(), &diag(277, UNMARKED));
    assert!(matches!(claim, Some(Claim::Take(_))));
    for emitter in [collected, reported] {
        assert!(emitter.follows_from_missing_macro(OF_APP));
        assert!(!emitter.follows_from_missing_macro(OF_RUNNER));
    }
}

// Property: a diagnostic without its code, a caret, or a handle asks no fact.
// Concern: a fact may query the compiler, which panics or blocks while an early diagnostic is
//   emitted.
// Handled: each stage builds the fact context after its gate.
#[test]
fn an_error_outside_the_gate_asks_no_fact() {
    let no_caret = |code| TestDiag {
        caret: None,
        ..diag(code, MISSING_GENERICS)
    };
    for (handle, diag, built, why) in [
        (handle(""), diag(425, MISSING_GENERICS), 0, "another code"),
        (handle(""), no_caret(782), 0, "a key without a caret"),
        (handle(""), no_caret(107), 0, "a header without a caret"),
        (None, diag(782, ""), 0, "a key without a handle"),
        (
            None,
            diag(107, MISSING_GENERICS),
            0,
            "a header without a handle",
        ),
        (handle(""), diag(107, "another message"), 1, "a message"),
        (
            handle(""),
            diag(277, UNMARKED),
            2,
            "a provider of a right key, which two stages ask about",
        ),
    ] {
        let mut emitter = TestEmitter::default();
        assert_eq!(emitter.run_stage(handle, &diag), None, "{why}");
        assert_eq!(emitter.built.get(), built, "{why}");
    }
}

// Property: an overflow on a recorded requirement is dropped, also without a handle, and another
//   code on the same text is left, without a copy of the requirements.
#[test]
fn only_an_overflow_follows_from_a_wrong_name() {
    for (code, context, expected, copied) in [
        (275, "Person", Some(Claim::Drop), 1),
        (275, "Robot", None, 1),
        (277, "Person", None, 0),
    ] {
        let mut emitter = TestEmitter {
            unprovable: vec![UnprovableRequirement {
                context: UnprovableContext::Exactly(context.to_owned()),
                required: "CanGreet".to_owned(),
            }],
            ..TestEmitter::default()
        };
        let claim = emitter.run_stage(None, &diag(code, OVERFLOW));
        assert_eq!(claim, expected, "E0{code} beside an entry of `{context}`");
        assert_eq!(emitter.copied.get(), copied, "E0{code}");
    }
}
