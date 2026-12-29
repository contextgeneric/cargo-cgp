//! Tests for the decision on a check entry that names no component, over a program given as lists.

use cargo_cgp_check_tables::{CheckOfNonComponent, ClassifyCheckOfNonComponent as _};

use crate::check_tables::check_cx::{CheckCx, ENTRY, hand_check, table_check, unit_check};

/// A program whose one entry names `shop::NotAKey`, which is no component's key, on `shop::App`.
fn program() -> CheckCx {
    let mut program = unit_check(&[]);
    program.check.component = "shop::NotAKey";
    program
}

/// The mistake of the entry of [`program`], in its table.
fn mistake() -> Option<(&'static str, CheckOfNonComponent)> {
    mistake_in("the table", "App")
}

/// The mistake of an entry for `shop::NotAKey` on `context`, in the table `check_trait`.
fn mistake_in(
    check_trait: &'static str,
    context: &str,
) -> Option<(&'static str, CheckOfNonComponent)> {
    let mistake = CheckOfNonComponent {
        context: context.to_owned(),
        key: "shop::NotAKey".to_owned(),
    };
    Some((check_trait, mistake))
}

// Property: a mistake is read exactly when the caret is on a check, a check macro of CGP's wrote
//   it, and no component has its key. The parameter that the entry names changes nothing. The
//   mistake names the type as the compiler prints it.
// Concern: two types of one name in one table would read alike, and the error on the second one
//   would be dropped as a repeat.
// Handled: the compiler prints the path of a type that shares its name.
#[test]
fn a_mistake_is_read_only_with_each_of_its_signs() {
    for signs in 0..16_u32 {
        let [on_check, is_of_table, is_key, has_params] =
            [0, 1, 2, 3].map(|place| signs & (1 << place) != 0);
        let mut program = program();
        if is_key {
            program.keys.push("shop::NotAKey");
        }
        if !is_of_table {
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
            program.classify_check_of_non_component(caret, None),
            expected,
            "on a check: {on_check}, of a table: {is_of_table}, a key: {is_key}, \
             parameters: {has_params}"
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
            program.classify_check_of_non_component(ENTRY, None),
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
    let by_hand = hand_check("by hand", "shop::App", "shop::NotAKey");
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
            program.classify_check_of_non_component(ENTRY, None),
            expected,
            "{why}"
        );
    }
}

// Property: where the checks of several contexts share a place, those of the context that the
//   message names decide, and each of them still has to be of one type. The mistake is in the table
//   of that context.
// Concern: one macro of the program can write the tables of several contexts, so the first check
//   there can be another context's.
// Handled: the message names the context of the requirement.
#[test]
fn the_context_that_the_message_names_is_read_alone() {
    let mall = |impl_did, component| table_check(impl_did, "shop::Mall", component, None);
    let for_mall = "shop::Mall: CanUseComponent<shop::NotAKey>";
    let beside_key = || {
        vec![
            mall("no key", "shop::NotAKey"),
            mall("key", "shop::ShowerComponent"),
        ]
    };
    for (beside, unmet, expected) in [
        (
            vec![mall("mall", "shop::NotAKey")],
            Some(for_mall),
            mistake_in("a trait", "Mall"),
        ),
        (
            vec![mall("mall", "shop::NotAKey")],
            Some("Greet: IsProviderFor<shop::NotAKey, shop::App>"),
            mistake(),
        ),
        (beside_key(), Some(for_mall), None),
        (
            beside_key(),
            Some("shop::App: CanUseComponent<shop::NotAKey>"),
            mistake(),
        ),
        (vec![mall("mall", "shop::NotAKey")], Some("u8: Clone"), None),
    ] {
        let mut program = program();
        program.beside = beside;
        assert_eq!(
            program.classify_check_of_non_component(ENTRY, unmet),
            expected,
            "{unmet:?}"
        );
    }
}
