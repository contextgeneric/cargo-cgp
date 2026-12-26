//! Tests for the decision on an entry that a check table lists twice, over a program given as
//! lists.

use cargo_cgp_check_tables::{CheckForm, ClassifyDuplicateCheck as _, DuplicateCheck};
use cargo_cgp_claim::Claim;

use crate::check_tables::check_cx::{
    CONFLICT, CheckCx, ENTRY, PlacedImpl, table_check, unit_check,
};

/// A program whose impls at [`CONFLICT`] are `placed`.
fn program(placed: Vec<PlacedImpl>) -> CheckCx {
    CheckCx {
        placed,
        ..unit_check(&[])
    }
}

/// The later of two checks of `GreeterComponent` on `App`.
fn repeated() -> PlacedImpl {
    table_check("later", "App", "GreeterComponent", None)
}

/// The mistake of a repeated `entry` on `context`.
fn mistake(context: &str, entry: &str) -> Option<Claim<DuplicateCheck>> {
    Some(Claim::Take(DuplicateCheck {
        context: context.to_owned(),
        entry: entry.to_owned(),
        times: 2,
    }))
}

// Property: the mistake keeps the count of the check at the caret.
#[test]
fn an_entry_listed_three_times_is_counted() {
    let mut found = repeated();
    found.check.as_mut().expect("a check").times = 3;
    let claim = program(vec![found]).classify_duplicate_check(CONFLICT);
    let Some(Claim::Take(mistake)) = claim else {
        panic!("no mistake");
    };
    assert_eq!(mistake.times, 3);
}

// Property: a repeated entry is named as a table writes it, with its parameters when it has any,
//   and each type keeps its lifetimes.
#[test]
fn an_entry_is_named_with_its_parameters() {
    for (context, component, params, entry) in [
        ("App", "GreeterComponent", None, "GreeterComponent"),
        (
            "App",
            "ShowerComponent",
            Some("&'static str"),
            "ShowerComponent: &'static str",
        ),
        (
            "Borrowed<'a>",
            "ReaderComponent",
            Some("(Life<'a>, u8)"),
            "ReaderComponent: (Life<'a>, u8)",
        ),
    ] {
        let placed = vec![table_check("later", context, component, params)];
        assert_eq!(
            program(placed).classify_duplicate_check(CONFLICT),
            mistake(context, entry)
        );
    }
}

// Property: a check is the mistake exactly when a check macro of CGP's wrote it and it is not known
//   as one of `delegate_and_check_components!`, whose is dropped. One of the program's own is left.
// Concern: a check trait that the program writes can be a check of the same context, so its
//   conflict would blame a table that the program lacks.
// Handled: who wrote the impl is asked first, whatever form its trait reads as.
#[test]
fn who_wrote_a_check_decides_its_conflict() {
    for (is_of_table, form, expected) in [
        (
            true,
            Some(CheckForm::CheckComponents),
            mistake("App", "GreeterComponent"),
        ),
        (
            true,
            Some(CheckForm::DelegateAndCheckComponents),
            Some(Claim::Drop),
        ),
        // A macro under another name has no form.
        (true, None, mistake("App", "GreeterComponent")),
        (false, Some(CheckForm::CheckComponents), None),
        (false, Some(CheckForm::DelegateAndCheckComponents), None),
        (false, None, None),
    ] {
        let why = format!("of a table: {is_of_table}, form: {form:?}");
        let mut found = repeated();
        found.is_of_table = is_of_table;
        found.check.as_mut().expect("a check").form = form;
        let claim = program(vec![found]).classify_duplicate_check(CONFLICT);
        assert_eq!(claim, expected, "{why}");
    }
}

// Property: the first check at the caret decides. An impl that is no check is passed over, and no
//   later check is looked at.
// Concern: a macro of the program can put the checks of several tables at one place, and a list of
//   parameters puts several checks on one key.
// Handled: the order of the impls settles which one is read.
#[test]
fn the_first_check_at_the_caret_decides() {
    let no_check = PlacedImpl {
        impl_did: "an impl",
        check: None,
        is_of_table: true,
    };
    let another = || table_check("another", "Mall", "PricerComponent", Some("u8"));
    let by_hand = || PlacedImpl {
        is_of_table: false,
        ..table_check("by hand", "Mall", "PricerComponent", None)
    };
    for (placed, expected, why) in [
        (vec![], None, "no impl"),
        (vec![no_check.clone()], None, "no check"),
        (
            vec![no_check, repeated()],
            mistake("App", "GreeterComponent"),
            "a check after another impl",
        ),
        (
            vec![repeated(), another()],
            mistake("App", "GreeterComponent"),
            "the first of two",
        ),
        (
            vec![another(), repeated()],
            mistake("Mall", "PricerComponent: u8"),
            "the other one first",
        ),
        (
            vec![by_hand(), repeated()],
            None,
            "one of the program's own first",
        ),
        (
            vec![repeated(), by_hand()],
            mistake("App", "GreeterComponent"),
            "one of the program's own later",
        ),
    ] {
        let claim = program(placed).classify_duplicate_check(CONFLICT);
        assert_eq!(claim, expected, "{why}");
    }
    let elsewhere = program(vec![repeated()]).classify_duplicate_check(ENTRY);
    assert_eq!(elsewhere, None, "another place");
}
