//! Tests for the decision on a check entry that names no component, over a program given as lists.

use cargo_cgp_check_tables::{CheckOfNonComponent, ClassifyCheckOfNonComponent as _};

use crate::check_tables::check_cx::{CheckCx, ENTRY, PlacedImpl, table_check, unit_check};

/// A program whose one entry names `shop::NotAKey`, which is no component's key, on `shop::App`.
fn program() -> CheckCx {
    let mut program = unit_check(&[]);
    program.check.component = "shop::NotAKey";
    program
}

/// The mistake of the entry of [`program`].
fn mistake() -> Option<CheckOfNonComponent> {
    Some(CheckOfNonComponent {
        context: "App".to_owned(),
        key: "NotAKey".to_owned(),
    })
}

// Property: a mistake is read exactly when the caret is on a check, a check macro of CGP's wrote
//   it, and no component has its key. The macro counts under any name, so the form of the check
//   changes nothing, and neither does the parameter that the entry names.
#[test]
fn a_mistake_is_read_only_with_each_of_its_signs() {
    for signs in 0..32_u32 {
        let [on_check, is_of_table, is_key, has_form, has_params] =
            [0, 1, 2, 3, 4].map(|place| signs & (1 << place) != 0);
        let mut program = program();
        program.is_check_of_table = is_of_table;
        if is_key {
            program.keys.push("shop::NotAKey");
        }
        if !has_form {
            program.check.form = None;
        }
        program.check.params = has_params.then_some("u8");
        let caret = if on_check { ENTRY } else { "elsewhere" };
        let expected = if on_check && is_of_table && !is_key {
            mistake()
        } else {
            None
        };
        assert_eq!(
            program.classify_check_of_non_component(caret),
            expected,
            "on a check: {on_check}, of a table: {is_of_table}, a key: {is_key}, a form: \
             {has_form}, parameters: {has_params}"
        );
    }
}

// Property: an associated type in the place of the key is a mistake exactly when the program
//   settles it and the type that it stands for is no component's key. The mistake names it as
//   written.
// Concern: a component's key behind an associated type can fail for a reason of its own, which the
//   report would hide.
// Handled: the type that it stands for is looked up, and one that nothing settles is left.
#[test]
fn an_associated_type_counts_as_what_it_stands_for() {
    for (stands_for, is_mistake) in [
        (Some("shop::ShowerComponent"), false),
        (Some("u8"), true),
        (None, false),
    ] {
        let mut program = program();
        program.associated = vec![("shop::NotAKey", stands_for)];
        let expected = mistake().filter(|_| is_mistake);
        assert_eq!(
            program.classify_check_of_non_component(ENTRY),
            expected,
            "stands for {stands_for:?}"
        );
    }
}

// Property: an entry is reported only when each check at its place is of its key and its context.
// Concern: an entry with more parameters than keys puts a check of each key on one place, and a
//   component among them can fail for a reason of its own, which the report would hide.
// Handled: any other check at the place leaves the error.
#[test]
fn an_entry_beside_another_check_is_left() {
    let by_hand = PlacedImpl {
        is_of_table: false,
        ..table_check("by hand", "shop::App", "shop::NotAKey", None)
    };
    for (beside, expected, why) in [
        (
            table_check("same", "shop::App", "shop::NotAKey", Some("u8")),
            mistake(),
            "the same key",
        ),
        (
            table_check("key", "shop::App", "shop::ShowerComponent", Some("u8")),
            None,
            "a component",
        ),
        (
            table_check("other", "shop::App", "shop::Other", None),
            None,
            "another type that is no key",
        ),
        (
            table_check("mall", "shop::Mall", "shop::NotAKey", None),
            None,
            "another context",
        ),
        (by_hand, None, "a check by hand"),
    ] {
        let mut program = program();
        program.beside = vec![beside];
        assert_eq!(
            program.classify_check_of_non_component(ENTRY),
            expected,
            "{why}"
        );
    }
}
