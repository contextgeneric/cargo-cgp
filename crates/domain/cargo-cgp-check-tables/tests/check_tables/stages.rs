//! Tests for the stages of the mistakes in a check table: their gates, and what they make of the
//! decisions, over a diagnostic, a memory, and a fact context of the test's own.

use std::cell::Cell;

use cargo_cgp_check_tables::{
    CheckAtUnitParameters, CheckAtUnitParametersStage, CheckForm, CheckMacroReader,
    CheckMacroReaderComponent, CheckMistake, CheckOfNonComponent, CheckOfNonComponentStage,
    DuplicateCheck, DuplicateCheckStage, DuplicateCheckTrait, DuplicateCheckTraitStage,
    HelpCheckAtUnitParameters, HelpCheckOfNonComponent, HelpDuplicateCheck,
    HelpDuplicateCheckTrait, PlanCheckAtUnitParameters, PlanCheckOfNonComponent,
    PlanDuplicateCheck, PlanDuplicateCheckTrait, ReportedCheck,
};
use cargo_cgp_claim::{Claim, FirstTake};
use cargo_cgp_facts::{DefIdTypeProviderComponent, HasSpanType, SpanTypeProviderComponent};
use cargo_cgp_plan::{ClassHelperComponent, ClassPlannerComponent, SpanPolicy};
use cargo_cgp_stage::{
    ArgumentReaderComponent, CanRunStage, DiagnosticReaderComponent,
    DiagnosticTypeProviderComponent, FactCxBuilder, FactCxBuilderComponent, Reshape,
    SpanReaderComponent, StageComponent,
};
use cargo_cgp_stage_testing::{ReadTestDiag, TestDiag};
use cgp::core::component::UseDispatch;
use cgp::prelude::*;

use crate::check_tables::check_cx::{
    CONFLICT, CheckCx, EARLIER, ENTRY, hand_check, table_check, unit_check,
};

/// The place of a definition that `check_components!` wrote.
const CHECKED: &str = "check_components!";
/// The place of another definition that `check_components!` wrote.
const CHECKED_LATER: &str = "a later check_components!";
/// The place of a definition that `delegate_and_check_components!` wrote.
const WIRED: &str = "delegate_and_check_components!";

/// A context that runs the stages, remembers the mistakes, and counts the fact contexts that it
/// builds.
#[derive(HasField)]
struct TestEmitter {
    /// The macro whose table lists an entry twice.
    repeated_in: CheckForm,
    /// The check trait of the table that holds the checks of `App`.
    table: &'static str,
    /// The components of the program, by their keys.
    keys: Vec<&'static str>,
    reported_check_mistakes: Vec<ReportedCheck<&'static str, &'static str>>,
    built: Cell<usize>,
}

/// Gives a program with one check without parameters and with an entry that a table lists twice,
/// over a handle that stands for the compiler's.
#[cgp_impl(new CountCheckCx)]
impl<'a> FactCxBuilder<'a, ()> for TestEmitter {
    type FactCx = CheckCx;

    fn fact_cx(&'a self, _handle: ()) -> CheckCx {
        self.built.set(self.built.get() + 1);
        let mut later = table_check("later", "App", "GreeterComponent", None);
        let repeated = later.check.as_mut().expect("a check");
        repeated.form = Some(self.repeated_in.clone());
        repeated.check_trait = self.table;
        let mut program = unit_check(&["String"]);
        program.check.check_trait = self.table;
        CheckCx {
            placed: vec![later, table_check("last", "Mall", "GreeterComponent", None)],
            earlier: vec![hand_check("by hand", "App", "GreeterComponent")],
            wired_twice: vec!["later"],
            keys: self.keys.clone(),
            parameterized: self.keys.clone(),
            ..program
        }
    }
}

/// Reads the macro from the name of the place.
#[cgp_impl(new ReadMacroOfPlace)]
#[use_type(HasSpanType.{Span = &'static str})]
impl CheckMacroReader {
    fn check_macro_at(&self, span: Span) -> Option<CheckForm> {
        match span {
            CHECKED | CHECKED_LATER => Some(CheckForm::CheckComponents),
            WIRED => Some(CheckForm::DelegateAndCheckComponents),
            _ => None,
        }
    }
}

delegate_components! {
    TestEmitter {
        open { ClassHelperComponent, ClassPlannerComponent };

        DiagnosticTypeProviderComponent: UseType<TestDiag<&'static str>>,
        [DefIdTypeProviderComponent, SpanTypeProviderComponent]: UseType<&'static str>,
        [
            DiagnosticReaderComponent,
            SpanReaderComponent,
            ArgumentReaderComponent,
        ]: ReadTestDiag,
        FactCxBuilderComponent: CountCheckCx,
        CheckMacroReaderComponent: ReadMacroOfPlace,
        StageComponent: FirstTake<Product![
            DuplicateCheckStage,
            DuplicateCheckTraitStage,
            CheckAtUnitParametersStage,
            CheckOfNonComponentStage,
        ]>,

        @ClassPlannerComponent.DuplicateCheck: PlanDuplicateCheck,
        @ClassHelperComponent.DuplicateCheck: HelpDuplicateCheck,
        @ClassPlannerComponent.DuplicateCheckTrait: PlanDuplicateCheckTrait,
        @ClassHelperComponent.DuplicateCheckTrait: HelpDuplicateCheckTrait,
        @ClassPlannerComponent.CheckAtUnitParameters: PlanCheckAtUnitParameters,
        @ClassHelperComponent.CheckAtUnitParameters: HelpCheckAtUnitParameters,
        @ClassPlannerComponent.CheckOfNonComponent: PlanCheckOfNonComponent,
        @ClassHelperComponent.CheckOfNonComponent: HelpCheckOfNonComponent,
        @ClassPlannerComponent.CheckMistake: UseDispatch,
        @ClassHelperComponent.CheckMistake: UseDispatch,
    }
}

/// An emitter that has reported nothing.
fn emitter() -> TestEmitter {
    TestEmitter {
        repeated_in: CheckForm::CheckComponents,
        table: "__CheckApp",
        keys: vec!["shop::ShowerComponent"],
        reported_check_mistakes: Vec::new(),
        built: Cell::new(0),
    }
}

/// The header of the reshape that `claim` holds, and the spans that stay, or `None` for another
/// claim.
fn reshaped(claim: Option<Claim<Reshape>>) -> Option<(String, SpanPolicy)> {
    match claim {
        Some(Claim::Take(reshape)) => Some((reshape.plan.header, reshape.span)),
        _ => None,
    }
}

/// The `E0428` on the check traits of two tables on `App`.
fn repeated_name() -> TestDiag<&'static str> {
    TestDiag {
        code: Some(428),
        caret: Some(CHECKED),
        label_places: vec![CHECKED],
        arguments: vec![("name", "__CheckApp")],
        ..TestDiag::default()
    }
}

/// The `E0277` of a check that names no parameters.
fn failed_check() -> TestDiag<&'static str> {
    TestDiag {
        code: Some(277),
        caret: Some(ENTRY),
        ..TestDiag::default()
    }
}

/// The `E0119` on the two impls of an entry that a table lists twice.
fn repeated_entry() -> TestDiag<&'static str> {
    TestDiag {
        code: Some(119),
        caret: Some(CONFLICT),
        label_places: vec![CHECKED],
        ..TestDiag::default()
    }
}

// Property: a repeated entry is reported, and the compiler's carets stay. The error on one in a
//   table that wires it too is dropped, and that is no report of the mistake.
// Relies on: the decision's tests in `duplicate_check_decision.rs`, and the wording's in
//   `wording.rs`.
#[test]
fn a_repeated_entry_is_reported_or_dropped_by_its_macro() {
    let claim = emitter().run_stage(Some(()), &repeated_entry());
    let (header, span) = reshaped(claim).expect("the stage reshapes the error");
    assert_eq!(
        header,
        "[CGP-E015] `check_components!` checks `GreeterComponent` twice for `App`"
    );
    assert_eq!(span, SpanPolicy::Keep);
    let mut wiring = emitter();
    wiring.repeated_in = CheckForm::DelegateAndCheckComponents;
    let claim = wiring.run_stage(Some(()), &repeated_entry());
    assert_eq!(claim, Some(Claim::Drop));
    assert_eq!(wiring.reported_check_mistakes, []);
}

// Property: an impl of the check trait that the program writes is told by the labelled place.
// Relies on: the kinds of conflict in `duplicate_check_decision.rs`.
#[test]
fn an_impl_by_hand_is_read_off_the_label() {
    let diag = TestDiag {
        label_places: vec![EARLIER],
        ..repeated_entry()
    };
    let (header, _) = reshaped(emitter().run_stage(Some(()), &diag)).expect("a reshape");
    assert_eq!(
        header,
        "[CGP-E015] the check of `GreeterComponent` for `App` conflicts with an impl that the \
         program writes"
    );
}

// Property: the errors on two contexts at one place are both reported, each by its message.
// Relies on: the choice among the checks at a place in `duplicate_check_decision.rs`.
#[test]
fn each_context_at_a_place_is_reported() {
    let mut emitter = emitter();
    for (message, header) in [
        (
            "conflicting implementations of trait `__CheckApp<GreeterComponent, ()>` for type `App`",
            "[CGP-E015] `check_components!` checks `GreeterComponent` twice for `App`",
        ),
        (
            "conflicting implementations of trait `__CheckMall<GreeterComponent, ()>` for type `Mall`",
            "[CGP-E015] `check_components!` checks `GreeterComponent` twice for `Mall`",
        ),
    ] {
        let diag = TestDiag {
            message: Some(message),
            ..repeated_entry()
        };
        let (found, _) = reshaped(emitter.run_stage(Some(()), &diag)).expect("a reshape");
        assert_eq!(found, header);
    }
}

// Property: a name that two check tables share is reported on both, the labelled one first, without
//   a handle and without a fact context.
// Relies on: the rule on the name in `check_trait_name.rs`, and the wording's tests in
//   `wording.rs`.
// Concern: name resolution reports the error, when a query to the compiler panics or blocks.
// Handled: the stage never builds the fact context.
#[test]
fn a_name_that_two_tables_share_is_reported_without_a_fact() {
    for handle in [Some(()), None] {
        let mut emitter = emitter();
        let claim = emitter.run_stage(handle, &repeated_name());
        let (header, span) = reshaped(claim).expect("the stage reshapes the error");
        assert_eq!(
            header,
            "[CGP-E016] two `check_components!` tables in one module check `App`"
        );
        assert!(matches!(span, SpanPolicy::TwoDefinitions { .. }));
        assert_eq!(emitter.built.get(), 0);
    }
    let mut mixed = repeated_name();
    mixed.label_places = vec![WIRED];
    let (header, _) = reshaped(emitter().run_stage(None, &mixed)).expect("a reshape");
    assert_eq!(
        header,
        "[CGP-E016] a `delegate_and_check_components!` table and a `check_components!` table in \
         one module name their check trait `__CheckApp`"
    );
}

// Property: an error on a repeated name is left when either definition is no check macro's, or when
//   the diagnostic lacks its code, its name, its caret, or its label.
#[test]
fn a_repeated_name_of_the_programs_own_is_left() {
    let own = Some("the program");
    for (diag, why) in [
        (
            TestDiag {
                caret: own,
                ..repeated_name()
            },
            "the later one is the program's",
        ),
        (
            TestDiag {
                label_places: own.into_iter().collect(),
                ..repeated_name()
            },
            "the earlier one is the program's",
        ),
        (
            TestDiag {
                code: Some(119),
                ..repeated_name()
            },
            "another code",
        ),
        (
            TestDiag {
                code: None,
                ..repeated_name()
            },
            "no code",
        ),
        (
            TestDiag {
                arguments: Vec::new(),
                ..repeated_name()
            },
            "no name",
        ),
        (
            TestDiag {
                caret: None,
                ..repeated_name()
            },
            "no caret",
        ),
        (
            TestDiag {
                label_places: Vec::new(),
                ..repeated_name()
            },
            "no label",
        ),
    ] {
        assert_eq!(emitter().run_stage(Some(()), &diag), None, "{why}");
    }
}

// Property: a failed check of an entry without parameters is reported over the caret alone.
// Relies on: the decision's tests in `unit_parameters_decision.rs`, and the wording's in
//   `wording.rs`.
#[test]
fn a_check_without_parameters_is_reported() {
    let claim = emitter().run_stage(Some(()), &failed_check());
    let (header, span) = reshaped(claim).expect("the stage reshapes the error");
    assert_eq!(
        header,
        "[CGP-E060] the check of `ShowerComponent` on `App` names no parameters, so it checks the \
         component at the unit parameters `()`"
    );
    assert_eq!(span, SpanPolicy::Primary);
}

// Property: a failed check of a type that is no component's key is reported over the caret alone,
//   once for all the errors of its entry, and again for an equal entry of another table.
// Relies on: the decision's tests in `non_component_decision.rs`, and the wording's in
//   `wording.rs`.
#[test]
fn a_check_of_no_component_is_reported() {
    let mut emitter = emitter();
    emitter.keys.clear();
    let claim = emitter.run_stage(Some(()), &failed_check());
    let (header, span) = reshaped(claim).expect("the stage reshapes the error");
    assert_eq!(
        header,
        "[CGP-E062] the check of `shop::ShowerComponent` on `App` names no component"
    );
    assert_eq!(span, SpanPolicy::Primary);
    let claim = emitter.run_stage(Some(()), &failed_check());
    assert_eq!(claim, Some(Claim::Drop));
    emitter.table = "shop::__CheckApp";
    let claim = emitter.run_stage(Some(()), &failed_check());
    assert_eq!(reshaped(claim), Some((header, span)));
}

// Property: a diagnostic without the code, a caret, or a handle is left, and no fact is asked about
//   it. One whose caret is on no check is left too.
// Concern: a fact may query the compiler, which panics or blocks while an early diagnostic is
//   emitted.
// Handled: the stage builds the fact context after its gate.
#[test]
fn a_failure_outside_the_gate_asks_no_fact() {
    let handle = Some(());
    for (handle, diag, built, why) in [
        (
            handle,
            TestDiag {
                code: Some(120),
                ..repeated_entry()
            },
            0,
            "another code on conflicting impls",
        ),
        (
            handle,
            TestDiag {
                caret: None,
                ..repeated_entry()
            },
            0,
            "no caret on conflicting impls",
        ),
        (None, repeated_entry(), 0, "no handle for conflicting impls"),
        (
            handle,
            TestDiag {
                caret: Some("a wiring entry"),
                ..repeated_entry()
            },
            1,
            "no check among conflicting impls",
        ),
        (
            handle,
            TestDiag {
                code: Some(599),
                ..failed_check()
            },
            0,
            "another code",
        ),
        (
            handle,
            TestDiag {
                code: None,
                ..failed_check()
            },
            0,
            "no code",
        ),
        (
            handle,
            TestDiag {
                caret: None,
                ..failed_check()
            },
            0,
            "no caret",
        ),
        (None, failed_check(), 0, "no handle"),
        (
            handle,
            TestDiag {
                caret: Some("a call"),
                ..failed_check()
            },
            // Each of the two stages that read this code builds one.
            2,
            "no check",
        ),
    ] {
        let mut emitter = emitter();
        assert_eq!(emitter.run_stage(handle, &diag), None, "{why}");
        assert_eq!(emitter.built.get(), built, "{why}");
    }
}

// Property: a mistake that the context reported already is dropped, and another one of the same
//   class is not. Neither is an equal one in another table, which reads alike.
// Concern: a second table with the same mistake lost its error until the first one was fixed.
// Handled: the memory holds the check trait of the table beside the mistake, or the place of the
//   error where two tables share the trait's name.
#[test]
fn a_repeated_mistake_is_dropped() {
    let mut emitter = emitter();
    for diag in [failed_check(), repeated_name(), repeated_entry()] {
        assert!(reshaped(emitter.run_stage(Some(()), &diag)).is_some());
        assert_eq!(emitter.run_stage(Some(()), &diag), Some(Claim::Drop));
    }
    emitter.table = "shop::__CheckApp";
    let of_a_later_name = TestDiag {
        caret: Some(CHECKED_LATER),
        ..repeated_name()
    };
    for diag in [failed_check(), of_a_later_name, repeated_entry()] {
        assert!(reshaped(emitter.run_stage(Some(()), &diag)).is_some());
        assert_eq!(emitter.run_stage(Some(()), &diag), Some(Claim::Drop));
    }
    let another = TestDiag {
        arguments: vec![("name", "__CheckMall")],
        ..repeated_name()
    };
    assert!(reshaped(emitter.run_stage(Some(()), &another)).is_some());
}
