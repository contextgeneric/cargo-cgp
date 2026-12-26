//! Tests for recognizing the text of a bound as an instance of one with parameters.

use cargo_cgp_trait_misuse::{is_instance_of_bound, is_instance_of_type};

/// The names of the parameters of every bound here.
fn params() -> Vec<String> {
    ["C", "T", "U", "N", "'a"].map(str::to_owned).to_vec()
}

/// `general` with each of its words that `given` names replaced by its text.
fn with(general: &str, given: &[(&str, &str)]) -> String {
    let is_word = |c: char| c.is_alphanumeric() || c == '_' || c == '\'';
    let mut text = String::new();
    let mut rest = general;
    while let Some(first) = rest.chars().next() {
        let end = match is_word(first) {
            true => rest.find(|c| !is_word(c)).unwrap_or(rest.len()),
            false => first.len_utf8(),
        };
        let (word, after) = rest.split_at(end);
        let replaced = given.iter().find(|(name, _)| *name == word);
        text.push_str(replaced.map_or(word, |(_, replacement)| replacement));
        rest = after;
    }
    text
}

// Property: for all bounds with parameters in the arguments of a type or a trait, in a tuple, and
//   behind a reference, and all texts for the parameters, the bound with these texts is an
//   instance. It is an instance of no other bound here.
#[test]
fn a_bound_is_an_instance_with_any_text_for_its_parameters() {
    let generals = [
        "GreetHello: IsProviderFor<GreeterComponent, C>",
        "GreetHello: IsProviderFor<RunnerComponent, C>",
        "polite::GreetHello: IsProviderFor<GreeterComponent, C>",
        "GreetWith<T>: IsProviderFor<GreeterComponent, C>",
        "GreetBoth<T, U>: IsProviderFor<GreeterComponent, C>",
        "GreetTimes<'a, T, N>: IsProviderFor<GreeterComponent, C>",
        "ShowAs<Vec<T>>: IsProviderFor<ShowerComponent, C, (&'a T, U)>",
        "ShowMut<T>: IsProviderFor<ShowerComponent, C, &'a mut T>",
        "ShowRef<T>: IsProviderFor<ShowerComponent, C, &T>",
    ];
    let texts = [
        "App",
        "a::App<u8>",
        "(u8, Vec<(bool, u8)>)",
        "&'static str",
        "fn(u8, &u16) -> Vec<u8>",
        "[u8; 3]",
        "_",
    ];
    for t in texts {
        for c in texts {
            let given = [("T", t), ("C", c), ("U", c), ("N", "3"), ("'a", "'static")];
            for (index, general) in generals.iter().enumerate() {
                let bound = with(general, &given);
                for (other_index, other) in generals.iter().enumerate() {
                    assert_eq!(
                        is_instance_of_bound(&bound, other, &params()),
                        index == other_index,
                        "`{bound}` of `{other}`"
                    );
                }
            }
        }
    }
}

// Property: a bound that differs from a general one in more than its parameters is no instance.
// Concern: one failure may come from the impl that the general bound describes, and another one
//   from a wrong argument, which the program has to fix as well.
// Handled: each parameter keeps the text that its first place gave it, and all other text is
//   compared.
#[test]
fn a_bound_with_another_argument_is_no_instance() {
    for (bound, general, why) in [
        (
            "GreetWith<u16>: IsProviderFor<GreeterComponent, App>",
            "GreetWith<u8>: IsProviderFor<GreeterComponent, C>",
            "an impl for one instance",
        ),
        (
            "ShowAs<u8>: IsProviderFor<ShowerComponent, App, u16>",
            "ShowAs<T>: IsProviderFor<ShowerComponent, C, T>",
            "a parameter in two places",
        ),
        (
            "RunHere: IsProviderFor<RunnerComponent, There>",
            "RunHere: IsProviderFor<RunnerComponent, Here>",
            "an impl for one context",
        ),
        (
            "ShowAs: IsProviderFor<ShowerComponent, App, &mut u8>",
            "ShowAs: IsProviderFor<ShowerComponent, C, &T>",
            "another kind of reference",
        ),
        (
            "ShowAs: IsProviderFor<ShowerComponent, App, (u8, u8, u8)>",
            "ShowAs: IsProviderFor<ShowerComponent, C, (T, U)>",
            "a longer tuple",
        ),
        (
            "GreetWith<u8, u16>: IsProviderFor<GreeterComponent, App>",
            "GreetWith<T>: IsProviderFor<GreeterComponent, C>",
            "more arguments",
        ),
        (
            "ShowAs: IsProviderFor<ShowerComponent, App, [u8; 2]>",
            "ShowAs: IsProviderFor<ShowerComponent, C, [T; 2]>",
            "a parameter in an array, which is not looked into",
        ),
        ("GreetHello", "GreetHello", "no bound"),
    ] {
        assert!(!is_instance_of_bound(bound, general, &params()), "{why}");
    }
}

// Property: the last arguments of a type or a trait may be missing exactly where the general bound
//   has a parameter for each, since the compiler leaves out an argument that is the default. The
//   same parameter is then missing in all of its places.
// Concern: a provider that is wired by its default argument, and checked for another type.
// Handled: the default is unknown, so a written argument for the same parameter does not match it.
#[test]
fn an_argument_that_is_the_default_may_be_missing() {
    for (bound, general, is_instance) in [
        (
            "GreetVia: IsProviderFor<GreeterComponent, App>",
            "GreetVia<T>: IsProviderFor<GreeterComponent, C>",
            true,
        ),
        (
            "GreetVia<u8>: IsProviderFor<GreeterComponent, App>",
            "GreetVia<T, U>: IsProviderFor<GreeterComponent, C>",
            true,
        ),
        (
            "ShowAny: IsProviderFor<ShowerComponent, App>",
            "ShowAny: IsProviderFor<ShowerComponent, C, T>",
            true,
        ),
        (
            "ShowAs: IsProviderFor<ShowerComponent, App, ShowAs>",
            "ShowAs<T>: IsProviderFor<ShowerComponent, C, ShowAs<T>>",
            true,
        ),
        (
            "ShowAs: IsProviderFor<ShowerComponent, App, u16>",
            "ShowAs<T>: IsProviderFor<ShowerComponent, C, T>",
            false,
        ),
        (
            "ShowAs<u8>: IsProviderFor<ShowerComponent, App>",
            "ShowAs<T>: IsProviderFor<ShowerComponent, C, T>",
            false,
        ),
        (
            "GreetVia: IsProviderFor<GreeterComponent, App>",
            "GreetVia<u8>: IsProviderFor<GreeterComponent, C>",
            false,
        ),
        (
            "ShowAny: IsProviderFor<ShowerComponent, App>",
            "ShowAny: IsProviderFor<ShowerComponent, C, (T, U)>",
            false,
        ),
    ] {
        let found = is_instance_of_bound(bound, general, &params());
        assert_eq!(found, is_instance, "`{bound}` of `{general}`");
    }
}

// Property: a type is an instance of one with parameters by the rules of a bound, and a type of
//   another name or with another argument is none.
// Relies on: the tests of `is_instance_of_bound`, whose comparison of a type this is.
#[test]
fn a_type_is_an_instance_by_the_rules_of_a_bound() {
    for (ty, general, is_instance) in [
        ("App<Vec<(u8, &str)>>", "App<T>", true),
        (
            "View<'_, Vec<u8>, (u16, u8)>",
            "View<'a, Vec<T>, (U, T)>",
            true,
        ),
        ("Grid<3>", "Grid<N>", true),
        ("App", "App", true),
        ("AppStore<u8>", "App<T>", false),
        ("other::App<u8>", "App<T>", false),
        ("App", "AppStore", false),
        ("App<u32>", "App<Vec<T>>", false),
        (
            "View<'_, Vec<u8>, (u16, u16)>",
            "View<'a, Vec<T>, (U, T)>",
            false,
        ),
    ] {
        let found = is_instance_of_type(ty, general, &params());
        assert_eq!(found, is_instance, "`{ty}` of `{general}`");
    }
}

// Property: two types that differ in a character, as those of two `Symbol!`s do, are no instances
//   of one another.
// Concern: a character begins with a quote, as a lifetime does, and lifetimes are not compared.
// Handled: a character ends with a quote too.
#[test]
fn a_character_is_no_lifetime() {
    let symbol =
        |a: char, b: char| format!("Get<Symbol<2, Chars<'{a}', Chars<'{b}', Nil>>>, &'_ T>");
    let general = symbol('a', 'b');
    assert!(is_instance_of_type(&symbol('a', 'b'), &general, &params()));
    for (a, b) in [('c', 'b'), ('a', 'c'), ('\'', 'b')] {
        let other = symbol(a, b);
        assert!(
            !is_instance_of_type(&other, &general, &params()),
            "`{other}`"
        );
    }
    assert!(is_instance_of_type("Life<'a>", "Life<'_>", &[]));
}
