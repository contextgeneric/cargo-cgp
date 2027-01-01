//! Tests for the wording of the mistakes in a check table.
//!
//! The providers of each mistake's header and help word its rustc-free model, here over hand-built
//! mistakes. The decisions fill the same models in from the generated items an error lands on.

use cargo_cgp_check_tables::{
    CheckAtUnitParameters, CheckConflict, CheckForm, CheckOfNonComponent, CheckTraitName,
    DuplicateCheck, DuplicateCheckTrait, HelpCheckAtUnitParameters, HelpCheckOfNonComponent,
    HelpDuplicateCheck, HelpDuplicateCheckTrait, PlanCheckAtUnitParameters,
    PlanCheckOfNonComponent, PlanDuplicateCheck, PlanDuplicateCheckTrait,
};
use cargo_cgp_plan::{ClassHelper as _, ClassPlanner as _};

// Property: a conflict names the entry as the table wrote it and the context, and says what it is
//   with. The `help` names two entries only where the table has two, and the attribute where the
//   table repeats a parameter or a provider there.
#[test]
fn a_conflict_of_a_check_names_its_kind() {
    let repeated = |times| CheckConflict::Repeated { times };
    let overlap = "[CGP-E015] the check of `ShowerComponent: u32` for `App` overlaps another one";
    let either = "remove `ShowerComponent: u32`, or the check that it overlaps";
    let by_hand = "[CGP-E015] the check of `ShowerComponent: u32` for `App` conflicts with an impl \
                   that the program writes";
    let checked = CheckForm::CheckComponents;
    let wired = CheckForm::DelegateAndCheckComponents;
    for (form, conflict, header, help) in [
        (
            &checked,
            repeated(2),
            "[CGP-E015] `check_components!` checks `ShowerComponent: u32` twice for `App`",
            "remove one of the two `ShowerComponent: u32` entries",
        ),
        (
            &checked,
            repeated(3),
            "[CGP-E015] `check_components!` checks `ShowerComponent: u32` 3 times for `App`",
            "remove all but one of the 3 `ShowerComponent: u32` entries",
        ),
        (
            &wired,
            repeated(2),
            "[CGP-E015] `delegate_and_check_components!` checks `ShowerComponent: u32` twice for \
             `App`",
            "name each parameter once in `#[check_params(...)]`",
        ),
        (&checked, CheckConflict::Overlapping, overlap, either),
        (&wired, CheckConflict::Overlapping, overlap, either),
        (
            &checked,
            CheckConflict::ImplByHand,
            by_hand,
            "remove that impl, since `check_components!` writes each impl of its check trait",
        ),
        (
            &wired,
            CheckConflict::ImplByHand,
            by_hand,
            "remove that impl, since `delegate_and_check_components!` writes each impl of its \
             check trait",
        ),
    ] {
        let mistake = DuplicateCheck {
            context: "App".to_owned(),
            entry: "ShowerComponent: u32".to_owned(),
            form: form.clone(),
            conflict,
        };
        assert_eq!(PlanDuplicateCheck::plan_class(&(), &mistake).header, header);
        assert_eq!(HelpDuplicateCheck::class_helps(&(), &mistake), [help]);
    }
    let of_provider = DuplicateCheck {
        context: "App".to_owned(),
        entry: "GreetHello".to_owned(),
        form: checked,
        conflict: CheckConflict::RepeatedProvider,
    };
    assert_eq!(
        PlanDuplicateCheck::plan_class(&(), &of_provider).header,
        "[CGP-E015] `check_components!` checks the provider `GreetHello` more than once for `App`"
    );
    assert_eq!(
        HelpDuplicateCheck::class_helps(&(), &of_provider),
        ["name each provider once in `#[check_providers(...)]`"]
    );
}

// Property: for all contexts c and check macros m, two tables of m deriving one check trait for
// c read as two m tables checking c, with the fix to merge or rename.
#[test]
fn two_tables_with_a_derived_check_trait_name_the_context_and_their_macro() {
    for (form, header) in [
        (
            CheckForm::CheckComponents,
            "[CGP-E016] two `check_components!` tables in one module check `App`",
        ),
        (
            CheckForm::DelegateAndCheckComponents,
            "[CGP-E016] two `delegate_and_check_components!` tables in one module check `App`",
        ),
    ] {
        let mistake = DuplicateCheckTrait {
            name: CheckTraitName::Derived {
                context: "App".to_owned(),
            },
            first: form.clone(),
            second: form.clone(),
        };
        assert_eq!(
            PlanDuplicateCheckTrait::plan_class(&(), &mistake).header,
            header,
            "{form:?}"
        );
        assert_eq!(
            HelpDuplicateCheckTrait::class_helps(&(), &mistake),
            ["merge the two tables, or name one table's check trait with `#[check_trait(...)]`"],
            "{form:?}",
        );
    }
}

// Property: two tables of one macro given one check-trait name read as two tables of that macro
// naming it, with the fix to merge or rename.
#[test]
fn two_tables_with_a_given_check_trait_name_it() {
    let mistake = DuplicateCheckTrait {
        name: CheckTraitName::Given {
            check_trait: "CheckApp".to_owned(),
        },
        first: CheckForm::CheckComponents,
        second: CheckForm::CheckComponents,
    };
    assert_eq!(
        PlanDuplicateCheckTrait::plan_class(&(), &mistake).header,
        "[CGP-E016] two `check_components!` tables in one module name their check trait `CheckApp`",
    );
    assert_eq!(
        HelpDuplicateCheckTrait::class_helps(&(), &mistake),
        ["merge the two tables, or give one of them another `#[check_trait(...)]` name"],
    );
}

// Property: tables of two macros given one check-trait name are each named by their macro, in
// written order, and the fix renames one check trait, since the tables cannot merge as written.
#[test]
fn tables_of_two_macros_with_a_given_check_trait_name_each_macro() {
    let mistake = DuplicateCheckTrait {
        name: CheckTraitName::Given {
            check_trait: "CheckApp".to_owned(),
        },
        first: CheckForm::CheckComponents,
        second: CheckForm::DelegateAndCheckComponents,
    };
    assert_eq!(
        PlanDuplicateCheckTrait::plan_class(&(), &mistake).header,
        "[CGP-E016] a `check_components!` table and a `delegate_and_check_components!` table in one module name their check trait `CheckApp`",
    );
    assert_eq!(
        HelpDuplicateCheckTrait::class_helps(&(), &mistake),
        ["give one of the tables another `#[check_trait(...)]` name"],
    );
}

// Property: the header names the entry and the context, and the help writes each parameter as the
//   macro of the table takes it. Without a parameter to offer, there is no help.
#[test]
fn a_check_at_unit_parameters_names_the_parameters_to_check() {
    let mistake = |form, parameters: &[&str]| CheckAtUnitParameters {
        context: "App".to_owned(),
        entry: "AreaCalculatorComponent".to_owned(),
        parameters: parameters.iter().map(|&p| p.to_owned()).collect(),
        form,
    };
    let delegate_and_check = mistake(CheckForm::DelegateAndCheckComponents, &["Rectangle"]);
    assert_eq!(
        PlanCheckAtUnitParameters::plan_class(&(), &delegate_and_check).header,
        "[CGP-E060] the check of `AreaCalculatorComponent` on `App` names no parameters, so it \
         checks the component at the unit parameters `()`",
    );
    for form in [
        CheckForm::CheckComponents,
        CheckForm::DelegateAndCheckComponents,
    ] {
        let offers_none = mistake(form, &[]);
        let helps = HelpCheckAtUnitParameters::class_helps(&(), &offers_none);
        assert!(helps.is_empty(), "{helps:?}");
    }
    assert_eq!(
        HelpCheckAtUnitParameters::class_helps(&(), &delegate_and_check),
        ["check it at the parameters its provider implements: `#[check_params(Rectangle)]`"],
    );
    assert_eq!(
        HelpCheckAtUnitParameters::class_helps(
            &(),
            &mistake(CheckForm::CheckComponents, &["Rectangle"])
        ),
        [
            "check it at the parameters its provider implements: `AreaCalculatorComponent: Rectangle`"
        ],
    );
    assert_eq!(
        HelpCheckAtUnitParameters::class_helps(
            &(),
            &mistake(CheckForm::CheckComponents, &["Rectangle", "Circle"])
        ),
        [
            "check it at the parameters its provider implements: `AreaCalculatorComponent: [Rectangle, Circle]`"
        ],
    );
    assert_eq!(
        HelpCheckAtUnitParameters::class_helps(
            &(),
            &mistake(
                CheckForm::DelegateAndCheckComponents,
                &["Rectangle", "Circle"],
            )
        ),
        [
            "check it at the parameters its provider implements: `#[check_params(Rectangle, Circle)]`"
        ],
    );
}

// Property: the header names the entry's key and the context, and the help asks for a component's
//   key.
#[test]
fn a_check_of_no_component_asks_for_a_key() {
    let mistake = CheckOfNonComponent {
        context: "App".to_owned(),
        key: "NotAKey".to_owned(),
    };
    assert_eq!(
        PlanCheckOfNonComponent::plan_class(&(), &mistake).header,
        "[CGP-E062] the check of `NotAKey` on `App` names no component",
    );
    assert_eq!(
        HelpCheckOfNonComponent::class_helps(&(), &mistake),
        ["name the key that `#[cgp_component]` defines, such as `GreeterComponent`"],
    );
}
