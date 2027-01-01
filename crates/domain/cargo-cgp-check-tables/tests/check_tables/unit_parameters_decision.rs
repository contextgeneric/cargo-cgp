//! Tests for the decision on a check entry without parameters, over a program given as lists.

use cargo_cgp_check_tables::{
    CheckAtUnitParameters, CheckForm, ClassifyCheckAtUnitParameters as _, unmet_requirement_in_text,
};

use crate::check_tables::check_cx::{CheckCx, ENTRY, table_check, unit_check};

/// The mistake that the decision reads at the entry of `program`, which it finds in the entry's own
/// table.
fn classify(program: &CheckCx) -> CheckAtUnitParameters {
    let found = program.classify_check_at_unit_parameters(ENTRY, None);
    let (check_trait, mistake) = found.expect("the entry names no parameters");
    assert_eq!(check_trait, "the table");
    mistake
}

// Property: a mistake is read exactly when the caret is on a check, a check macro of CGP's wrote
//   it, the entry names no parameters, the component takes some, the text of the entry is at hand,
//   and the parameters are what it lacks. They are when the check would pass at some, or when the
//   context wires the component and `()` cannot be its parameters.
// Concern: the caret of a check by hand is on its context, which a report would name as the entry.
// Handled: a check that no macro wrote has no form, and is left.
#[test]
fn a_mistake_is_read_only_with_each_of_its_signs() {
    for signs in 0..256_u32 {
        let [
            on_check,
            of_table,
            names_none,
            takes_some,
            would_pass,
            has_text,
            accepts_unit,
            is_wired,
        ] = [0, 1, 2, 3, 4, 5, 6, 7].map(|place| signs & (1 << place) != 0);
        let mut program = unit_check(if would_pass { &["String"] } else { &[] });
        if !of_table {
            program.check.form = None;
        }
        if !names_none {
            program.check.params = Some("u8");
        }
        if !takes_some {
            program.parameterized.clear();
        }
        if !has_text {
            program.entry_text = None;
        }
        if !accepts_unit {
            program.unit_accepting.clear();
        }
        if !is_wired {
            program.wired.clear();
        }
        let lacks_params = would_pass || (is_wired && !accepts_unit);
        let caret = if on_check { ENTRY } else { "elsewhere" };
        assert_eq!(
            program
                .classify_check_at_unit_parameters(caret, None)
                .is_some(),
            on_check && of_table && names_none && takes_some && has_text && lacks_params,
            "on a check: {on_check}, of a table: {of_table}, names no parameters: {names_none}, \
             the component takes some: {takes_some}, the check would pass at some: {would_pass}, \
             the text is at hand: {has_text}, `()` can be them: {accepts_unit}, the component is \
             wired: {is_wired}"
        );
    }
}

// Property: the parameters are offered once each, by how they read, in the order of their impls.
// Concern: two impls can give one type, and two types of one name read alike, so a help that listed
//   each would offer the same entry twice.
// Handled: the decision compares what it wrote.
#[test]
fn each_parameter_is_offered_once() {
    let program = unit_check(&["u8", "std::String", "shop::Coin", "u8", "bank::Coin"]);
    assert_eq!(classify(&program).parameters, ["u8", "String", "Coin"]);
}

// Property: a component whose parameters cannot be `()` offers what the check would pass at, and
//   nothing where no particular parameters are known.
#[test]
fn a_component_without_unit_parameters_offers_what_is_known() {
    for passing in [&[][..], &["(u8, u16)"]] {
        let mut program = unit_check(passing);
        program.unit_accepting.clear();
        assert_eq!(classify(&program).parameters, passing);
    }
}

// Property: the mistake names the context by its own name and the entry as the program wrote it,
//   with the macro of its table.
#[test]
fn a_mistake_says_how_the_entry_is_written() {
    for form in [
        CheckForm::CheckComponents,
        CheckForm::DelegateAndCheckComponents,
    ] {
        let mut program = unit_check(&["String"]);
        program.check.form = Some(form.clone());
        program.entry_text = Some("shop::ShowerComponent");
        assert_eq!(
            classify(&program),
            CheckAtUnitParameters {
                context: "App".to_owned(),
                entry: "shop::ShowerComponent".to_owned(),
                parameters: vec!["String".to_owned()],
                form,
            }
        );
    }
}

// Property: of the checks of several contexts at one place, the one of the context that the message
//   is about is the mistake, in its own table, whether the requirement is on the context or on its
//   provider. There is none when the message is about no context there.
// Concern: one macro of the program can write several tables, whose entries share a place. The
//   first check there can be one that passes, and the error on another context would read as a
//   repeat.
// Handled: the message names the context whose check fails.
#[test]
fn the_context_that_the_message_names_decides() {
    let mut program = unit_check(&["u8"]);
    program.beside = vec![table_check(
        "another",
        "shop::Mall<T>",
        "shop::ShowerComponent",
        None,
    )];
    for (requirement, expected) in [
        (
            "Show: IsProviderFor<ShowerComponent, shop::App>",
            Some(("the table", "App")),
        ),
        (
            "Show: IsProviderFor<ShowerComponent, shop::Mall<T>>",
            Some(("a trait", "Mall<T>")),
        ),
        (
            "shop::Mall<T>: CanUseComponent<ShowerComponent>",
            Some(("a trait", "Mall<T>")),
        ),
        (
            "Show: IsProviderFor<ShowerComponent, other::shop::App>",
            None,
        ),
        ("shop::Apple: CanUseComponent<ShowerComponent>", None),
    ] {
        let message = format!("the trait bound `{requirement}` is not satisfied");
        let unmet = unmet_requirement_in_text(&message);
        assert_eq!(unmet, Some(requirement));
        let mistake = program.classify_check_at_unit_parameters(ENTRY, unmet);
        assert_eq!(
            mistake
                .as_ref()
                .map(|(check_trait, found)| (*check_trait, &*found.context)),
            expected,
            "{requirement}"
        );
    }
    assert_eq!(program.classify_check_at_unit_parameters(ENTRY, None), None);
    assert_eq!(unmet_requirement_in_text("mismatched types"), None);
}
