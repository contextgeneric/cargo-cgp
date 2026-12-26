//! Tests for the decision on an entry that a check table lists twice, over a program given as
//! lists.

use cargo_cgp_check_tables::{
    CheckForm, ClassifyDuplicateCheck as _, DuplicateCheck, NamedConflict, named_conflict_in_text,
};
use cargo_cgp_claim::Claim;

use crate::check_tables::check_cx::{
    CONFLICT, CheckCx, ENTRY, PlacedImpl, table_check, unit_check,
};

/// A message that names neither the trait nor the type.
const UNNAMED: NamedConflict<'_> = NamedConflict {
    check_trait: None,
    context: None,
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
    let claim = program(vec![found]).classify_duplicate_check(CONFLICT, UNNAMED);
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
            program(placed).classify_duplicate_check(CONFLICT, UNNAMED),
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
        let claim = program(vec![found]).classify_duplicate_check(CONFLICT, UNNAMED);
        assert_eq!(claim, expected, "{why}");
    }
}

// Property: of several checks at the caret that the message fits alike, the first one decides. An
//   impl that is no check is passed over.
// Concern: a macro of the program can put the checks of several tables at one place, and a list of
//   parameters puts several checks on one key.
// Handled: the order of the impls settles which one is read.
#[test]
fn the_first_of_equal_checks_at_the_caret_decides() {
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
        let claim = program(placed).classify_duplicate_check(CONFLICT, UNNAMED);
        assert_eq!(claim, expected, "{why}");
    }
    let elsewhere = program(vec![repeated()]).classify_duplicate_check(ENTRY, UNNAMED);
    assert_eq!(elsewhere, None, "another place");
}

/// An `E0119`'s message on the check of `args` for the type `context`.
fn message(args: &str, context: &str) -> String {
    format!("conflicting implementations of trait `__Check<{args}>` for type `{context}`")
}

// Property: of several checks at the caret, one of the context that the message names decides, then
//   one of the same type with other arguments. Among those, the check that the message names comes
//   first, then a repeated one, then the first. The order of the checks changes the answer only
//   where the rest is equal.
// Concern: the error on a second context would read as the first one's, and be dropped as a repeat.
// Handled: the message names both the context and the entry, apart from the parts left open.
#[test]
fn the_check_that_the_message_names_decides() {
    let check = |context, component, params, times| {
        let mut found = table_check("a check", context, component, Some(params));
        found.impl_did = Box::leak(format!("{context} {component} {params}").into_boxed_str());
        let check = found.check.as_mut().expect("a check");
        check.impl_did = found.impl_did;
        check.times = times;
        found
    };
    let once = |context, params| check(context, "Shower", params, 1);
    let twice = |context, params| check(context, "Shower", params, 2);
    for (checks, message, expected, why) in [
        (
            [twice("Shop", "u8"), twice("Mall", "u8")],
            message("Shower, u8", "Mall"),
            ("Mall", "Shower: u8"),
            "the context named",
        ),
        (
            [twice("Shop<T>", "u8"), twice("Mall<T>", "u8")],
            message("Shower, u8", "Mall<_>"),
            ("Mall<T>", "Shower: u8"),
            "the context named without its argument",
        ),
        (
            [twice("Shop<u8>", "u8"), twice("Shop<u16>", "u8")],
            message("Shower, u8", "Shop<u16>"),
            ("Shop<u16>", "Shower: u8"),
            "the instance named",
        ),
        (
            [twice("Shop<T>", "u8"), once("Shop<u16>", "u8")],
            message("Shower, u8", "Shop<u16>"),
            ("Shop<u16>", "Shower: u8"),
            "the instance named beside a repeat of a generic one",
        ),
        (
            [twice("App", "String"), twice("App", "u8")],
            message("Shower, u8", "App"),
            ("App", "Shower: u8"),
            "the entry named",
        ),
        (
            [check("App", "Pricer", "u8", 2), twice("App", "u8")],
            message("Shower, u8", "App"),
            ("App", "Shower: u8"),
            "the component named",
        ),
        (
            [once("App<T>", "&'a str"), twice("App<T>", "Vec<&'a str>")],
            message("Shower, Vec<&str>", "App<_>"),
            ("App<T>", "Shower: Vec<&'a str>"),
            "the repeated entry when the message prints no check",
        ),
        (
            [once("App<T>", "T"), twice("App<T>", "u8")],
            "another message".to_owned(),
            ("App<T>", "Shower: u8"),
            "the repeated entry when the message names nothing",
        ),
    ] {
        let [first, second] = checks;
        for placed in [vec![first.clone(), second.clone()], vec![second, first]] {
            let conflict = named_conflict_in_text(&message);
            let claim = program(placed).classify_duplicate_check(CONFLICT, conflict);
            let Some(Claim::Take(mistake)) = claim else {
                panic!("no mistake: {why}");
            };
            let named = (&*mistake.context, &*mistake.entry);
            assert_eq!(named, expected, "{why}");
        }
    }
}
