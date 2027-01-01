//! Tests for the decision on an entry whose key skips its parameters, over a program given as
//! lists.

use cargo_cgp_entry_generics::{
    ClassifyEntryParametersNotInKey as _, EntryParameter, EntryParametersNotInKey, EntryTable,
    ParameterUse,
};

use crate::entry_generics::entry_cx::{
    ProgramImpl, context_entry, in_loop, namespace_entry, param, program, provider_impl, twin_of,
};

/// What the decision makes of the parameter `caret` in a program of `impls`. It names an impl of
/// the entry in each program of these tests.
fn classify(impls: Vec<ProgramImpl>, caret: &'static str) -> Option<EntryParametersNotInKey> {
    let (entry, mistake) = program(impls).classify_entry_parameters_not_in_key(caret)?;
    assert_eq!(entry, "the entry");
    Some(mistake)
}

/// The parameters of an entry named `names`, each with its kind.
fn parameters(names: &[&str]) -> Vec<EntryParameter> {
    let declared = names.iter().map(|name| param(name));
    declared
        .map(|found| EntryParameter {
            name: found.name,
            kind: found.kind,
        })
        .collect()
}

/// The mistake in an entry for `GreeterComponent` that uses the parameters `names` in `provider`.
fn mistake(table: EntryTable, names: &[&str], provider: &str) -> EntryParametersNotInKey {
    EntryParametersNotInKey {
        table,
        key: "GreeterComponent".to_owned(),
        parameters: parameters(names),
        used: ParameterUse::Provider(provider.to_owned()),
    }
}

// Property: an entry is reported with its table, a context or a namespace, by its own name.
#[test]
fn an_entry_is_reported_in_either_table() {
    let provider = "GreetWith<T>";
    let entry = context_entry(&["T"], "GreeterComponent", provider);
    let person = EntryTable::Context("Person".to_owned());
    assert_eq!(
        classify(vec![twin_of(&entry), entry], "T"),
        Some(mistake(person, &["T"], provider))
    );
    let entry = namespace_entry(&["T"], "GreeterComponent", provider);
    let namespace = EntryTable::Namespace("AppNamespace".to_owned());
    assert_eq!(
        classify(vec![entry], "T"),
        Some(mistake(namespace, &["T"], provider))
    );
}

// Property: the mistake names every parameter that nothing binds, in the order that the entry
//   declares them, whichever of them the caret is on: a type, a constant, and a lifetime that the
//   provider names. A caret on a parameter that is bound, or on a lifetime that nothing uses, gives
//   none.
#[test]
fn each_unbound_parameter_gives_the_same_mistake() {
    let provider = "GreetWith<'a, N, U>";
    let mut entry = context_entry(&["'a", "N", "T", "U"], "GreeterComponent", provider);
    entry.self_ty = "Person<T>";
    let table = EntryTable::Context("Person<T>".to_owned());
    let expected = mistake(table.clone(), &["'a", "N", "U"], provider);
    for caret in ["'a", "N", "U"] {
        assert_eq!(classify(vec![entry.clone()], caret), Some(expected.clone()));
    }
    assert_eq!(classify(vec![entry.clone()], "T"), None);

    entry.delegate = Some("GreetWith<U>");
    let expected = mistake(table, &["N", "U"], "GreetWith<U>");
    assert_eq!(classify(vec![entry.clone()], "U"), Some(expected));
    assert_eq!(classify(vec![entry], "'a"), None);
}

// Property: a parameter that a bound on an associated type settles is bound.
// Relies on: the tests of `unbound_params`.
#[test]
fn a_bound_of_the_entry_binds_a_parameter() {
    let mut entry = context_entry(&["T", "U"], "Wrap<T>", "GreetWith<U>");
    entry.bindings = vec![("T", "U")];
    assert_eq!(classify(vec![entry], "U"), None);
}

// Property: a registration is left, which the impl of its provider gives away. The impls that stand
//   beside an entry, its own twin and another registration, give nothing away.
#[test]
fn a_registration_is_told_from_an_entry() {
    let entry = || namespace_entry(&["T"], "GreeterComponent", "GreetWith<T>");
    let beside = |mut other: ProgramImpl| {
        other.name = "the other impl";
        vec![entry(), other]
    };
    assert_eq!(classify(beside(provider_impl(&["T"])), "T"), None);
    let of_context = context_entry(&["T"], "GreeterComponent", "GreetWith<T>");
    for other in [entry(), twin_of(&of_context)] {
        assert!(classify(beside(other.clone()), "T").is_some(), "{other:?}");
    }
    // A provider's impl does not count against an entry of a context.
    let impls = vec![provider_impl(&["T"]), of_context];
    assert!(classify(impls, "T").is_some());
}

// Property: an entry of a loop is left while the loop's variable is unbound, and is reported for
//   its own parameter once the key binds the variable.
#[test]
fn an_unbound_loop_variable_is_another_mistake() {
    let skips = in_loop(context_entry(&["U"], "GreeterComponent", "GreetWith<U>"));
    for caret in ["T", "Provider", "U"] {
        assert_eq!(classify(vec![skips.clone()], caret), None, "on `{caret}`");
    }
    let uses = in_loop(context_entry(&["U"], "@app.T", "GreetWith<U>"));
    let found = classify(vec![uses], "U").expect("the entry's own parameter");
    assert_eq!(found.parameters, parameters(&["U"]));
}

// Property: a loop over a table that is no namespace reads as an entry with the loop's variables.
#[test]
fn a_loop_over_another_table_reads_as_an_entry() {
    let mut entry = in_loop(context_entry(&[], "GreeterComponent", "Provider"));
    entry.bounds = vec![("T", "Sized"), ("T", "TableOfTypes")];
    for caret in ["T", "Provider"] {
        let found = classify(vec![entry.clone()], caret).expect("the key skips the variables");
        assert_eq!(found.parameters, parameters(&["T", "Provider"]));
        assert_eq!(found.used, ParameterUse::Value);
    }
}

// Property: the mistake says what uses the parameters: a provider as the entry wrote it, another
//   part of the value, or nothing.
#[test]
fn the_use_of_a_parameter_follows_from_the_value() {
    for (delegate, expected) in [
        (
            Some("GreetWith<T>"),
            ParameterUse::Provider("GreetWith<T>".to_owned()),
        ),
        (
            Some("shop::Named<'static, T>"),
            ParameterUse::Provider("Named<'static, T>".to_owned()),
        ),
        (Some("RedirectLookup<App, @app.T>"), ParameterUse::Value),
        (Some("(Table<T> as DelegateComponent)"), ParameterUse::Value),
        (Some("T"), ParameterUse::Value),
        (Some("GreetHello"), ParameterUse::Unused),
        (
            Some("RedirectLookup<App, @app.greeter>"),
            ParameterUse::Unused,
        ),
        (None, ParameterUse::Unused),
    ] {
        let mut entry = context_entry(&["T"], "GreeterComponent", "");
        entry.delegate = delegate;
        let found = classify(vec![entry], "T").expect("the key skips `T`");
        assert_eq!(found.used, expected, "{delegate:?}");
    }
}

// Property: a `type` statement shows the type that it binds, as the program wrote it, and never the
//   `UseType` around it. A parameter that is the whole type has nothing around it to show. The same
//   holds in a namespace.
#[test]
fn a_statement_shows_the_type_that_it_binds() {
    for (delegate, binds, expected) in [
        (
            "UseType<Vec<T>>",
            "Vec<T>",
            ParameterUse::Provider("Vec<T>".to_owned()),
        ),
        ("UseType<T>", "T", ParameterUse::Value),
        ("UseType<String>", "String", ParameterUse::Unused),
    ] {
        for mut entry in [
            context_entry(&["T"], "ScalarTypeProviderComponent", delegate),
            namespace_entry(&["T"], "ScalarTypeProviderComponent", delegate),
        ] {
            entry.binds = Some(binds);
            let found = classify(vec![entry], "T").expect("the key skips `T`");
            assert_eq!(found.used, expected, "`{binds}`");
        }
    }
}

// Property: a provider is named only when its text shows the lifetime that it uses, as a whole
//   word.
// Concern: the compiler prints a reference without its lifetime, so a help would point at a
//   lifetime that the text of the provider lacks.
// Handled: the lifetime is looked for in the printed text of the provider.
#[test]
fn a_provider_that_hides_the_lifetime_is_not_named() {
    let shown = ParameterUse::Provider("GreetRef<'a>".to_owned());
    for (delegate, expected) in [
        ("GreetRef<'a>", shown),
        ("GreetWith<&'a u8>", ParameterUse::Value),
    ] {
        let entry = context_entry(&["'a"], "GreeterComponent", delegate);
        let found = classify(vec![entry], "'a").expect("the key skips the lifetime");
        assert_eq!(found.used, expected, "`{delegate}`");
    }
}

// Property: a key reads as the entry wrote it, and an entry for every key, or for one without a
//   wording, ends the search.
#[test]
fn a_key_without_a_wording_leaves_the_error() {
    for key in [
        "@app.GreeterComponent",
        "GreeterComponent",
        "String",
        "Wrap<T>",
    ] {
        let entry = context_entry(&["T", "U"], key, "GreetWith<U>");
        let found = classify(vec![entry], "U").expect("the key skips `U`");
        assert_eq!(found.key, key);
    }
    for key in ["T", "@?.T"] {
        let mut later = context_entry(&["U"], "GreeterComponent", "GreetWith<U>");
        later.name = "a later entry";
        let entry = context_entry(&["T", "U"], key, "GreetWith<U>");
        assert_eq!(classify(vec![entry, later], "U"), None, "`{key}`");
    }
}
