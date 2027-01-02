//! Tests for the decision on the check of an entry that conflicts with another one, over a program
//! given as lists.

use cargo_cgp_check_tables::{
    CheckConflict, CheckForm, ClassifyDuplicateCheck as _, DuplicateCheck, NamedConflict,
    named_conflict_in_text,
};
use cargo_cgp_claim::Claim;

use crate::check_tables::check_cx::{
    CONFLICT, CheckCx, EARLIER, ENTRY, PlacedImpl, hand_check, provider_check, table_check,
    unit_check,
};

/// A message that names neither the trait nor the type.
const UNNAMED: NamedConflict<'_> = NamedConflict {
    check_trait: None,
    checked: None,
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

/// The claim on `mistake`, which the decision finds in the table of the checks in these programs.
fn taken(mistake: DuplicateCheck) -> Option<Claim<(&'static str, DuplicateCheck)>> {
    Some(Claim::Take(("a trait", mistake)))
}

/// The mistake of a repeated `entry` on `context`.
fn mistake(context: &str, entry: &str) -> Option<Claim<(&'static str, DuplicateCheck)>> {
    taken(DuplicateCheck {
        context: context.to_owned(),
        entry: entry.to_owned(),
        form: CheckForm::CheckComponents,
        conflict: CheckConflict::Repeated { times: 2 },
    })
}

// Property: a check conflicts with an impl by hand exactly when one stands at the other place. With
//   none there, the count of the entry tells its own repeat from the check of another entry, and a
//   repeat keeps its count.
// Concern: the table of an entry that overlaps another one, or that the program also implements by
//   hand, lists the entry once, so a `help` to remove one of two entries has none to remove.
// Handled: only a count above one is a repeat, and the impl at the other place is read first.
#[test]
fn a_check_tells_what_it_conflicts_with() {
    let counted = |times| {
        let mut found = repeated();
        found.check.as_mut().expect("a check").times = times;
        found
    };
    let table = || table_check("earlier", "App", "GreeterComponent", None);
    let by_hand = || hand_check("by hand", "App", "GreeterComponent");
    let no_check = || PlacedImpl {
        check: None,
        ..by_hand()
    };
    let repeats = |times| CheckConflict::Repeated { times };
    for (times, earlier, other, expected, why) in [
        (2, vec![table()], Some(EARLIER), repeats(2), "a repeat"),
        (3, vec![table()], Some(EARLIER), repeats(3), "a third"),
        (2, vec![by_hand()], None, repeats(2), "no other place"),
        (2, vec![by_hand()], Some(ENTRY), repeats(2), "nothing there"),
        (
            2,
            vec![no_check()],
            Some(EARLIER),
            repeats(2),
            "an impl of another trait",
        ),
        (
            1,
            vec![table()],
            Some(EARLIER),
            CheckConflict::Overlapping,
            "another entry",
        ),
        (
            1,
            vec![],
            None,
            CheckConflict::Overlapping,
            "one entry alone",
        ),
        (
            1,
            vec![by_hand()],
            Some(EARLIER),
            CheckConflict::ImplByHand,
            "an impl by hand",
        ),
        (
            2,
            vec![table(), by_hand()],
            Some(EARLIER),
            CheckConflict::ImplByHand,
            "an impl by hand beside a repeat",
        ),
    ] {
        let program = CheckCx {
            earlier,
            ..program(vec![counted(times)])
        };
        let claim = program.classify_duplicate_check(CONFLICT, other, UNNAMED);
        let Some(Claim::Take((_, mistake))) = claim else {
            panic!("no mistake: {why}");
        };
        assert_eq!(mistake.conflict, expected, "{why}");
    }
}

// Property: two checks of a provider at one place conflict by their entries, as the checks of a
//   context do. Two at different places conflict by their providers: the mistake names the provider
//   when both name it, and there is none when the providers only overlap.
// Concern: each mention of a provider has a check for each entry, so a `help` to remove an entry
//   would be wrong for a provider that is named twice.
// Handled: the checks of one mention share its place, so another place is another mention.
#[test]
fn a_repeated_provider_is_told_from_a_repeated_entry() {
    let check =
        |impl_did, provider| provider_check(impl_did, provider, "App", "GreeterComponent", None);
    let of_provider = taken(DuplicateCheck {
        context: "App".to_owned(),
        entry: "Greet".to_owned(),
        form: CheckForm::CheckComponents,
        conflict: CheckConflict::RepeatedProvider,
    });
    let by_hand = || {
        taken(DuplicateCheck {
            context: "App".to_owned(),
            entry: "GreeterComponent".to_owned(),
            form: CheckForm::CheckComponents,
            conflict: CheckConflict::ImplByHand,
        })
    };
    for (earlier, other, expected, why) in [
        (
            vec![],
            Some(CONFLICT),
            mistake("App", "GreeterComponent"),
            "one place",
        ),
        (
            vec![],
            None,
            mistake("App", "GreeterComponent"),
            "no other place",
        ),
        (
            vec![check("earlier", "Greet")],
            Some(EARLIER),
            of_provider,
            "the provider again",
        ),
        (
            vec![check("earlier", "Greet<T>")],
            Some(EARLIER),
            None,
            "another provider",
        ),
        (
            vec![hand_check("by hand", "App", "GreeterComponent")],
            Some(EARLIER),
            by_hand(),
            "an impl by hand",
        ),
    ] {
        let program = CheckCx {
            earlier,
            ..program(vec![check("first", "Greet"), check("later", "Greet")])
        };
        let claim = program.classify_duplicate_check(CONFLICT, other, UNNAMED);
        assert_eq!(claim, expected, "{why}");
    }
}

// Property: of the checks of one provider at its place, the one whose component and parameters the
//   message names decides, also where the message writes the context with other arguments.
// Concern: every entry of the table stands at that place, so the first one would be named for a
//   conflict of a later one.
// Handled: the component and the parameters are read apart from the context between them. Where
//   the message names other parameters than any entry, the component is named alone, and without
//   its key when the message names another one.
#[test]
fn the_entry_of_a_provider_check_is_read_off_the_message() {
    let check = |impl_did, component, params| {
        let mut found = provider_check(impl_did, "Show", "App<T>", component, params);
        found.check.as_mut().expect("a check").times = 1;
        found
    };
    let entries = [
        check("greeter", "Greeter", None),
        check("list", "Shower", Some("Vec<T>")),
        check("byte", "Shower", Some("u8")),
        check("pair", "Pricer", Some("Pair<Greeter, u8>")),
        check("keyed", "Keyed<(T, u8)>", Some("(T, u8)")),
        check("keyed by a byte", "Keyed<u8>", Some("u8")),
    ];
    for (args, expected) in [
        ("Greeter, App<u8>, ()", "Greeter"),
        ("Shower, App<u8>, u8", "Shower: u8"),
        ("Shower, App<u8>, Vec<u8>", "Shower"),
        (
            "Pricer, App<_>, Pair<Greeter, u8>",
            "Pricer: Pair<Greeter, u8>",
        ),
        ("Keyed<u8>, App<u8>, u8", "Keyed<u8>: u8"),
        ("Keyed<(u8, u8)>, App<u8>, (u8, u8)", "Keyed"),
    ] {
        let message =
            format!("conflicting implementations of trait `__CheckApp<{args}>` for type `Show`");
        let mut placed = entries.to_vec();
        for _ in 0..2 {
            let conflict = named_conflict_in_text(&message);
            let claim = program(placed.clone()).classify_duplicate_check(CONFLICT, None, conflict);
            let Some(Claim::Take((_, mistake))) = claim else {
                panic!("no mistake: {args}");
            };
            assert_eq!(mistake.entry, expected, "{args}");
            placed.reverse();
        }
    }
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
            program(placed).classify_duplicate_check(CONFLICT, None, UNNAMED),
            mistake(context, entry)
        );
    }
}

// Property: a check of the program's own is left. One of a table is the mistake, with the macro of
//   its table, unless a `delegate_and_check_components!` table wires its entry twice, which drops
//   it.
// Concern: a check trait that the program writes can be a check of the same context, so its
//   conflict would blame a table that the program lacks.
// Handled: an impl that no check macro wrote has no form, and is left.
// Concern: the checks of such a table can conflict while the wiring does not, so a drop would leave
//   the build to fail without an error.
// Handled: the check is dropped only for an entry that is wired twice.
#[test]
fn who_wrote_a_check_decides_its_conflict() {
    let written_in = |form| {
        taken(DuplicateCheck {
            context: "App".to_owned(),
            entry: "GreeterComponent".to_owned(),
            form,
            conflict: CheckConflict::Repeated { times: 2 },
        })
    };
    let checked = || Some(CheckForm::CheckComponents);
    let wired = || Some(CheckForm::DelegateAndCheckComponents);
    for (form, is_wired_twice, expected) in [
        (checked(), false, written_in(CheckForm::CheckComponents)),
        // The table that wires the entry twice is another one, whose own error stays.
        (checked(), true, written_in(CheckForm::CheckComponents)),
        (wired(), true, Some(Claim::Drop)),
        (
            wired(),
            false,
            written_in(CheckForm::DelegateAndCheckComponents),
        ),
        (None, false, None),
        (None, true, None),
    ] {
        let why = format!("form: {form:?}, twice: {is_wired_twice}");
        let mut found = repeated();
        found.check.as_mut().expect("a check").form = form;
        let mut program = program(vec![found]);
        if is_wired_twice {
            program.wired_twice.push("later");
        }
        let claim = program.classify_duplicate_check(CONFLICT, None, UNNAMED);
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
        trait_did: "a trait",
        check: None,
    };
    let another = || table_check("another", "Mall", "PricerComponent", Some("u8"));
    let by_hand = || hand_check("by hand", "Mall", "PricerComponent");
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
        let claim = program(placed).classify_duplicate_check(CONFLICT, None, UNNAMED);
        assert_eq!(claim, expected, "{why}");
    }
    let elsewhere = program(vec![repeated()]).classify_duplicate_check(ENTRY, None, UNNAMED);
    assert_eq!(elsewhere, None, "another place");
}

/// An `E0119`'s message on the check of `args` for the type `context`.
fn message(args: &str, context: &str) -> String {
    format!("conflicting implementations of trait `__Check<{args}>` for type `{context}`")
}

// Property: a check whose trait has the name that the message gives decides before any other, and
//   the module of the trait does not count. The mistake is in the table of that trait.
// Concern: a macro of the program can write tables for contexts that the message prints alike up to
//   their arguments, as `Wrap<Shop<_>>` and `Wrap<Mall<_>>`, or that it prints as no check does.
// Handled: the tables of one module have check traits of different names.
#[test]
fn the_check_trait_that_the_message_names_decides_first() {
    let of_trait = |trait_did, impl_did, context, times| {
        let mut found = PlacedImpl {
            trait_did,
            ..table_check(impl_did, context, "Shower", Some("u8"))
        };
        let check = found.check.as_mut().expect("a check");
        check.check_trait = trait_did;
        check.times = times;
        found
    };
    for (named, context) in [
        ("CheckB", "Wrap<Mall<_>>"),
        ("shops::CheckB", "Wrap<Mall<_>>"),
        // The context and the count of the other check fit better.
        ("CheckB", "Wrap<Shop<T>>"),
    ] {
        let message = format!(
            "conflicting implementations of trait `{named}<Shower, u8>` for type `{context}`"
        );
        let first = of_trait("shops::CheckA", "first", "Wrap<Shop<T>>", 2);
        let second = of_trait("shops::CheckB", "second", "Wrap<Mall<T>>", 1);
        for placed in [vec![first.clone(), second.clone()], vec![second, first]] {
            let conflict = named_conflict_in_text(&message);
            let claim = program(placed).classify_duplicate_check(CONFLICT, None, conflict);
            let Some(Claim::Take((check_trait, mistake))) = claim else {
                panic!("no mistake: {message}");
            };
            assert_eq!(check_trait, "shops::CheckB", "{message}");
            assert_eq!(mistake.context, "Wrap<Mall<T>>", "{message}");
        }
    }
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
            let claim = program(placed).classify_duplicate_check(CONFLICT, None, conflict);
            let Some(Claim::Take((_, mistake))) = claim else {
                panic!("no mistake: {why}");
            };
            let named = (&*mistake.context, &*mistake.entry);
            assert_eq!(named, expected, "{why}");
        }
    }
}
