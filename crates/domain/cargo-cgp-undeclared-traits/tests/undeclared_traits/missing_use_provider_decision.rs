//! Tests for the decision on an inner provider without its import, over a program given as lists.

use cargo_cgp_facts::{TraitParam, WrittenType};
use cargo_cgp_undeclared_traits::{ClassifyMissingUseProvider as _, MissingUseProvider};

use crate::undeclared_traits::call_cx::{
    CARET, Change, FN_IMPL, Fixed, Kind, PROVIDER_IMPL, ProgramCx, call_in, declared, shop, types,
};

/// The program [`shop`] where the provider of [`PROVIDER_IMPL`] calls `Inner::greet`.
fn greeting() -> ProgramCx {
    let mut program = shop();
    let inner = WrittenType::<ProgramCx>::Param("greet::Inner");
    program.calls = vec![call_in(PROVIDER_IMPL, 1, "greet", Some(inner))];
    program
}

/// The mistake at the caret.
fn classify(program: &ProgramCx) -> Option<MissingUseProvider> {
    program.classify_missing_use_provider(CARET)
}

/// The mistake on the inner provider `inner`, to import by `provider_trait`.
fn mistake(inner: &str, provider_trait: Option<&str>, unresolved: &[&str]) -> MissingUseProvider {
    MissingUseProvider {
        inner: inner.to_owned(),
        provider_trait: provider_trait.map(str::to_owned),
        unresolved: unresolved.iter().map(|&name| name.to_owned()).collect(),
    }
}

// Property: a type parameter is reported only for a call at the caret through it, in the impl of a
//   definition of CGP, and only while the impl does not bound that parameter by the provider trait.
#[test]
fn an_inner_provider_is_reported_only_with_each_of_its_signs() {
    let expected = Some(mistake("Inner", Some("Greeter"), &[]));
    assert_eq!(classify(&greeting()), expected);
    let changed = |change: Change| {
        let mut program = greeting();
        change(&mut program);
        classify(&program)
    };
    let left: [(&str, Change); 7] = [
        ("no call", |program| program.calls.clear()),
        ("the call of a method", |program| {
            program.calls[0].1.qualifier = None;
        }),
        ("a call through a struct", |program| {
            program.calls[0].1.qualifier = Some(WrittenType::<ProgramCx>::Definition);
        }),
        ("a call in no impl", |program| {
            program.calls[0].1.impl_did = None;
        }),
        ("an impl by hand", |program| {
            program.definition_impls.clear()
        }),
        ("imported already", |program| {
            program.bounds = vec![(PROVIDER_IMPL, "shop::Greeter", "?Inner")];
        }),
        ("no provider trait has the function", |program| {
            program.calls[0].1.function = "wave".to_owned();
        }),
    ];
    for (why, change) in left {
        assert_eq!(changed(change), None, "{why}");
    }
    let bounded = changed(|program| {
        program.bounds = vec![
            (PROVIDER_IMPL, "shop::Greeter", "?T"),
            (PROVIDER_IMPL, "shop::Greeter", "Inner"),
            (PROVIDER_IMPL, "shop::Reader", "?Inner"),
            (FN_IMPL, "shop::Greeter", "?Inner"),
        ];
    });
    assert_eq!(bounded, expected, "another bound is no import");
}

// Property: in the impl of a provider, only a parameter that stands in the provider's own type is
//   an inner provider. In the impl of a function, every parameter of that impl is one. A parameter
//   of something else, such as a function inside the impl, never is.
// Concern: `Value::describe(value)` on the component's own parameter needs an ordinary bound, which
//   `#[use_provider]` does not write.
// Handled: the component's parameter does not stand in the provider's type.
#[test]
fn an_inner_provider_is_a_parameter_of_the_provider() {
    let named = |param: &'static str, self_type: &'static str| {
        let mut program = greeting();
        let qualifier = Some(WrittenType::<ProgramCx>::Param(param));
        program.calls = vec![call_in(PROVIDER_IMPL, 1, "greet", qualifier)];
        program.headers[1].1.self_type = self_type;
        classify(&program).map(|found| found.inner)
    };
    for (param, self_type, expected) in [
        ("greet::Inner", "GreetTwice<?Inner>", Some("Inner")),
        ("greet::Inner", "GreetAll<Vec<?Inner>, ?T>", Some("Inner")),
        ("greet::T", "GreetAll<Vec<?Inner>, ?T>", Some("T")),
        ("greet::T", "GreetTwice<?Inner>", None),
        ("greet::Inner", "GreetHello", None),
        ("inside::Inner", "GreetTwice<?Inner>", None),
    ] {
        let found = named(param, self_type);
        assert_eq!(found.as_deref(), expected, "`{param}` of `{self_type}`");
    }

    let mut in_fn = greeting();
    let of = |param| Some(WrittenType::<ProgramCx>::Param(param));
    in_fn.calls = vec![call_in(FN_IMPL, 1, "greet", of("wave::T"))];
    assert_eq!(classify(&in_fn), Some(mistake("T", Some("Greeter"), &[])));
    in_fn.calls = vec![call_in(FN_IMPL, 1, "greet", of("inside::T"))];
    assert_eq!(classify(&in_fn), None);
}

// Property: of several calls at the caret, the last whose qualifier names a definition decides. A
//   method call, a call through `Self`, and one through a primitive are passed.
#[test]
fn the_last_call_through_a_definition_decides() {
    type Written = WrittenType<ProgramCx>;
    for passed in [None, Some(Written::ImplSelf(FN_IMPL)), Some(Written::Other)] {
        let mut program = greeting();
        program
            .calls
            .push(call_in(PROVIDER_IMPL, 2, "greet", passed));
        assert!(classify(&program).is_some(), "{passed:?}");
    }
    let mut program = greeting();
    let other = Some(Written::Definition);
    program
        .calls
        .push(call_in(PROVIDER_IMPL, 2, "greet", other));
    assert_eq!(classify(&program), None, "the later one names a struct");
    program.calls.reverse();
    assert!(classify(&program).is_some());
}

// Property: the context of a provider's impl is no inner provider, by its name. The impl of a trait
//   that is no provider trait has no such context, so its first argument reads as an inner
//   provider.
// Concern: `Self::greet(…)` in a provider is written with the context's parameter, and the trait
//   that it lacks is a dependency for `#[uses]`.
#[test]
fn the_context_is_no_inner_provider() {
    let mut program = greeting();
    let of_context = Some(WrittenType::<ProgramCx>::Param("greet::Context"));
    program.calls = vec![call_in(PROVIDER_IMPL, 1, "greet", of_context)];
    assert_eq!(classify(&program), None);
    let of_first = Some(WrittenType::<ProgramCx>::Param("wave::T"));
    program.calls = vec![call_in(FN_IMPL, 1, "greet", of_first)];
    assert_eq!(classify(&program), Some(mistake("T", Some("Greeter"), &[])));
}

// Property: the provider trait is that of the impl when it has the function, whatever other
//   provider traits have it, and otherwise the only provider trait that does, or the only one of
//   several that is in scope at the call. Two others are ambiguous when both are in scope or
//   neither is.
#[test]
fn the_provider_trait_is_the_impls_own_or_the_only_one() {
    let other = |path, lo| declared(path, Kind::Provider, lo, "greet");
    let named = |program: &ProgramCx| classify(program).and_then(|found| found.provider_trait);
    let mut program = greeting();
    program.traits.insert(0, other("mall::AllGreeter", 100));
    program.traits.push(other("mall::LoudGreeter", 120));
    assert_eq!(named(&program).as_deref(), Some("Greeter"), "its own");
    let own = program.traits.iter_mut();
    let mut own = own.filter(|declared| declared.path == "shop::Greeter");
    own.next().expect("the trait is declared").functions[0].0 = "wave";
    assert_eq!(classify(&program), None, "two others");
    for (in_scope, expected) in [
        (&[(1, "mall::AllGreeter")][..], Some("AllGreeter")),
        (&[(1, "mall::LoudGreeter")], Some("LoudGreeter")),
        (&[(1, "mall::AllGreeter"), (1, "mall::LoudGreeter")], None),
        (&[(1, "shop::CanGreet")], None),
        (&[(2, "mall::AllGreeter")], None),
    ] {
        program.in_scope = in_scope.to_vec();
        assert_eq!(named(&program).as_deref(), expected, "{in_scope:?}");
    }
    program.in_scope.clear();
    program.traits.pop();
    assert_eq!(
        named(&program).as_deref(),
        Some("AllGreeter"),
        "the only one"
    );
}

// Property: a provider trait is written by the name that the module has for it, or else by that of
//   its declaration. One with the context alone has no arguments, whatever kind its parameter is.
//   One with further parameters has the argument that the call fixes for each, a generic parameter
//   of the impl included, and the name of each that stays open. It is not written when a parameter
//   is a lifetime or a constant, or in the impl of another kind of trait.
#[test]
fn a_provider_trait_is_written_with_its_further_arguments() {
    let with_params = |params: Vec<TraitParam>, arguments: &[Option<&'static str>]| {
        let mut program = greeting();
        program.traits[0].params = params;
        program.fixed = vec![Fixed {
            call: 1,
            function: "shop::Greeter",
            leading: vec!["?Inner", "?Context"],
            skip_receiver: false,
            arguments: arguments.to_vec(),
        }];
        program
    };
    let params = || types(&["Context", "A", "B"]);
    let mut renamed = with_params(params(), &[Some("u8"), None]);
    renamed.module_names = vec![(PROVIDER_IMPL, "shop::Greeter", "Greets")];
    let expected = mistake("Inner", Some("Greets<u8, B>"), &["B"]);
    assert_eq!(classify(&renamed), Some(expected), "by the module's name");
    for (arguments, written, unresolved) in [
        (
            [Some("u8"), Some("Vec<?T>")],
            "Greeter<u8, Vec<T>>",
            &[][..],
        ),
        ([None, Some("?T")], "Greeter<A, T>", &["A"]),
        ([None, None], "Greeter<A, B>", &["A", "B"]),
    ] {
        let program = with_params(params(), &arguments);
        let expected = mistake("Inner", Some(written), unresolved);
        assert_eq!(classify(&program), Some(expected), "{arguments:?}");
    }
    let without = Some(mistake("Inner", None, &[]));
    for place in 0..3 {
        let mut mixed = params();
        mixed[place].is_type = false;
        let mut program = with_params(mixed, &[]);
        program.fixed.clear();
        assert_eq!(classify(&program), without, "the parameter {place}");
    }
    let bare = Some(mistake("Inner", Some("Greeter"), &[]));
    for params in [Vec::new(), types(&["Context"])] {
        assert_eq!(classify(&with_params(params, &[])), bare);
    }

    let mut in_fn = with_params(params(), &[]);
    in_fn.fixed.clear();
    in_fn.calls[0].1.impl_did = Some(FN_IMPL);
    in_fn.impl_params = vec![(FN_IMPL, "greet::Inner")];
    assert_eq!(classify(&in_fn), without, "the impl of a function");
}
