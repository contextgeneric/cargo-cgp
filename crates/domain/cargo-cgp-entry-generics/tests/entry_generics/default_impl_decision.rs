//! Tests for the decision on a generic registration, over a program given as lists.

use cargo_cgp_entry_generics::{ClassifyGenericDefaultImpl as _, GenericDefaultImpl, ProviderUse};

use crate::entry_generics::entry_cx::{
    ProgramImpl, context_entry, namespace_entry, program, provider_impl,
};

/// The mistake that names `provider` at `key`, with the parameter `parameter`.
fn mistake(
    provider: &str,
    key: &str,
    parameter: &str,
    provider_use: ProviderUse,
) -> GenericDefaultImpl {
    GenericDefaultImpl {
        provider: provider.to_owned(),
        key: key.to_owned(),
        parameter: parameter.to_owned(),
        provider_use,
    }
}

/// Check what the decision makes of the registration of `provider` at `key`, whose parameter
/// `caret` the provider's impl declares too.
fn check_registration(
    declares: &[&'static str],
    key: &'static str,
    provider: &'static str,
    caret: &'static str,
    expected: Option<GenericDefaultImpl>,
) {
    let registration = namespace_entry(declares, key, provider);
    let program = program(vec![provider_impl(declares), registration]);
    assert_eq!(
        program.classify_generic_default_impl(caret),
        expected.map(|mistake| ("the entry", mistake)),
        "`{provider}` at `{key}`, on `{caret}`"
    );
}

// Property: a provider that does not name the parameter is reported at each kind of key that has a
//   wording, and at no other.
#[test]
fn a_provider_without_the_parameter_is_reported_at_any_key() {
    for key in ["String", "Wrap<U>", "ShowComponent", "@app.ShowComponent"] {
        let expected = mistake("ShowText", key, "T", ProviderUse::Unnamed);
        check_registration(&["T", "U"], key, "shop::ShowText", "T", Some(expected));
    }
    check_registration(&["T"], "@?", "ShowText", "T", None);
}

// Property: a provider that names the parameter is reported only at a type, which stands in the
//   parameter's place, and only when that leaves no parameter in the provider: a type, a constant,
//   or a lifetime.
#[test]
fn a_provider_with_the_parameter_is_reported_at_a_type_alone() {
    let at_key = ProviderUse::AtKey("ShowWith<String>".to_owned());
    let expected = mistake("ShowWith<T>", "String", "T", at_key);
    check_registration(&["T"], "String", "ShowWith<T>", "T", Some(expected));
    for key in ["ShowComponent", "@app.ShowComponent"] {
        check_registration(&["T"], key, "ShowWith<T>", "T", None);
    }
    for (other, provider) in [
        ("U", "ShowPair<T, U>"),
        ("N", "ShowPadded<T, N>"),
        ("'a", "ShowRef<'a, T>"),
    ] {
        check_registration(&["T", other], "String", provider, "T", None);
    }
}

// Property: a provider that names a constant or a lifetime is reported at each kind of key, for the
//   parameter at the caret, also when it names another one. One that does not name it is reported
//   as with a type.
#[test]
fn a_constant_or_a_lifetime_is_reported_at_any_key() {
    let (value, lifetime) = (ProviderUse::Value, ProviderUse::Lifetime);
    for key in ["String", "ShowComponent", "@app.ShowComponent"] {
        for (declares, provider, caret, provider_use) in [
            (&["N"][..], "ShowPadded<N>", "N", &value),
            (&["'a"], "ShowRef<'a>", "'a", &lifetime),
            (&["'a", "N"], "ShowMix<'a, N>", "N", &value),
            (&["'a", "N"], "ShowMix<'a, N>", "'a", &lifetime),
            (&["T", "N"], "ShowPadded<T, N>", "N", &value),
            (&["N"], "ShowText", "N", &ProviderUse::Unnamed),
        ] {
            let expected = mistake(provider, key, caret, provider_use.clone());
            check_registration(declares, key, provider, caret, Some(expected));
        }
    }
}

/// A registration of `ShowText` at `String`, under a name of its own.
fn later() -> ProgramImpl {
    let mut later = namespace_entry(&["T"], "String", "ShowText");
    later.name = "a later registration";
    later
}

// Property: an impl of another trait, one whose header names the parameter, and one whose value is
//   no struct or keeps a parameter at its key are passed for a later one.
#[test]
fn an_impl_that_is_no_mistake_is_passed() {
    // The impl of a provider makes a registration of the later one.
    let of_provider = || {
        let mut found = provider_impl(&["T"]);
        found.name = "the impl of the later provider";
        found
    };
    let every_provider = namespace_entry(&["T"], "String", "T");
    let two_parameters = namespace_entry(&["T", "U"], "String", "ShowPair<T, U>");
    let in_header = namespace_entry(&["T"], "Wrap<T>", "ShowText");
    let of_context = context_entry(&["T"], "ShowComponent", "ShowText");
    for first in [
        provider_impl(&["T"]),
        of_context,
        in_header,
        every_provider,
        two_parameters,
    ] {
        assert_eq!(
            program(vec![of_provider(), first.clone()]).classify_generic_default_impl("T"),
            None,
            "{first:?}"
        );
        assert_eq!(
            program(vec![of_provider(), first.clone(), later()]).classify_generic_default_impl("T"),
            Some((
                "a later registration",
                mistake("ShowText", "String", "T", ProviderUse::Unnamed)
            )),
            "{first:?}"
        );
    }
}

// Property: an entry that the program writes in a namespace is no registration, whatever its value
//   uses, since no provider's impl declares its parameter.
#[test]
fn an_entry_of_a_namespace_is_no_registration() {
    for provider in [
        "ShowText",
        "ShowWith<T>",
        "RedirectLookup<App, @app.shower>",
    ] {
        let entry = namespace_entry(&["T"], "String", provider);
        let twin = context_entry(&["T"], "String", provider);
        for impls in [vec![entry.clone()], vec![entry, twin]] {
            assert_eq!(program(impls).classify_generic_default_impl("T"), None);
        }
    }
}

// Property: a registration that maps its key to nothing, or whose key has no wording, ends the
//   search, so the error is left.
#[test]
fn a_registration_that_cannot_be_named_ends_the_search() {
    let mut without_value = namespace_entry(&["T"], "String", "ShowText");
    without_value.delegate = None;
    let unworded = namespace_entry(&["T"], "@?", "ShowText");
    let at_component = namespace_entry(&["T"], "ShowComponent", "ShowWith<T>");
    for first in [without_value, unworded, at_component] {
        assert_eq!(
            program(vec![provider_impl(&["T"]), first.clone(), later()])
                .classify_generic_default_impl("T"),
            None,
            "{first:?}"
        );
    }
}
