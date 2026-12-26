//! Tests for the decision on a check entry without parameters, over a program given as lists.

use cargo_cgp_check_tables::{
    CheckAtUnitParameters, CheckForm, ClassifyCheckAtUnitParameters as _,
};

use crate::check_tables::check_cx::{CheckCx, ENTRY, unit_check};

/// The mistake that the decision reads at the entry of `program`.
fn classify(program: &CheckCx) -> CheckAtUnitParameters {
    program
        .classify_check_at_unit_parameters(ENTRY)
        .expect("the entry names no parameters")
}

// Property: a mistake is read exactly when the caret is on a check, a check macro of CGP's wrote
//   it, the entry names no parameters, the component takes some, the check would pass at some, and
//   the text of the entry is at hand.
// Concern: the caret of a check by hand is on its context, which a report would name as the entry.
// Handled: a check that no macro wrote has no form, and is left.
#[test]
fn a_mistake_is_read_only_with_each_of_its_signs() {
    for signs in 0..64_u32 {
        let [
            on_check,
            of_table,
            names_none,
            takes_some,
            would_pass,
            has_text,
        ] = [0, 1, 2, 3, 4, 5].map(|place| signs & (1 << place) != 0);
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
        let caret = if on_check { ENTRY } else { "elsewhere" };
        assert_eq!(
            program.classify_check_at_unit_parameters(caret).is_some(),
            on_check && of_table && names_none && takes_some && would_pass && has_text,
            "on a check: {on_check}, of a table: {of_table}, names no parameters: {names_none}, \
             the component takes some: {takes_some}, the check would pass at some: {would_pass}, \
             the text is at hand: {has_text}"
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
