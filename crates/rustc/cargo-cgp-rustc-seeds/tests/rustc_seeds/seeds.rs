//! The requirement of a trait, built from the parameters that a check groups.

use cargo_cgp_rustc_seeds::{consumer_obligation, provider_obligation};
use cargo_cgp_rustc_testing::{trait_named, with_subject};
use rustc_middle::ty::PolyTraitClause;
use rustc_middle::ty::print::with_forced_trimmed_paths;

/// Consumer traits by their parameters, and one that no component can have.
const TRAITS: &str = "
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
    #[cgp_component(Shower)]
    pub trait CanShow<T> { fn show(&self, value: &T); }
    #[cgp_component(Converter)]
    pub trait CanConvert<From, To> { fn convert(&self, from: From) -> To; }
    #[cgp_component(LentReader)]
    pub trait CanRead<'a, T> { fn read(&self, from: &'a T); }
    pub trait HasSize<const SIZE: usize> {}
    pub struct App;
    pub struct Given;
";

/// The words of a requirement, by the names of its types.
fn words(required: Option<PolyTraitClause<'_>>) -> Option<String> {
    required.map(|required| with_forced_trimmed_paths!(required.to_string()))
}

/// Check what the group `params` gives for the trait `consumer`, as a requirement of `App`.
fn check_consumer(consumer: &str, params: &str, expected: Option<&str>) {
    let subject = format!("Subject = (App, {params})");
    with_subject(TRAITS, &subject, |tcx, pair, _| {
        let [app, params] = pair.tuple_fields()[..] else {
            panic!("the alias is a pair");
        };
        let found = consumer_obligation(tcx, app, trait_named(tcx, consumer), params);
        assert_eq!(words(found).as_deref(), expected, "`{consumer}`: {params}");
    });
}

// Property: a group gives each parameter of the trait back, in order. A tuple is one parameter for
//   a trait with one. A lifetime comes back from the type that holds it.
#[test]
fn a_group_gives_the_parameters_of_its_trait() {
    check_consumer("CanGreet", "()", Some("App: CanGreet"));
    check_consumer("CanShow", "u8", Some("App: CanShow<u8>"));
    check_consumer("CanShow", "()", Some("App: CanShow<()>"));
    check_consumer("CanShow", "(u8, u16)", Some("App: CanShow<(u8, u16)>"));
    check_consumer("CanConvert", "(u8, u16)", Some("App: CanConvert<u8, u16>"));
    check_consumer(
        "CanRead",
        "(cgp::core::field::types::Life<'static>, u8)",
        Some("App: CanRead<'static, u8>"),
    );
}

// Property: a group that does not fit the parameters gives nothing, and neither does a trait with a
//   constant among them.
#[test]
fn a_group_that_does_not_fit_gives_nothing() {
    check_consumer("CanGreet", "u8", None);
    check_consumer("CanConvert", "u8", None);
    check_consumer("CanConvert", "(u8, u16, u32)", None);
    check_consumer("CanRead", "(u8, u16)", None);
    check_consumer("HasSize", "u8", None);
}

/// Check what the group `params` gives for the traits of a component, as a requirement of `Given`
/// that serves `App`.
fn check_provider(traits: (&str, &str), params: &str, expected: Option<&str>) {
    let (consumer, provider) = traits;
    let subject = format!("Subject = (App, Given, {params})");
    with_subject(TRAITS, &subject, |tcx, types, _| {
        let [app, given, params] = types.tuple_fields()[..] else {
            panic!("the alias has three types");
        };
        let (consumer, provider) = (trait_named(tcx, consumer), trait_named(tcx, provider));
        let found = provider_obligation(tcx, given, provider, app, consumer, params);
        assert_eq!(words(found).as_deref(), expected, "{params}");
    });
}

// Property: the context comes after the lifetimes and before the types. A group that does not fit
//   the consumer trait, or a provider trait of another component, gives nothing.
#[test]
fn a_provider_trait_takes_the_context_among_its_parameters() {
    check_provider(("CanGreet", "Greeter"), "()", Some("Given: Greeter<App>"));
    check_provider(
        ("CanConvert", "Converter"),
        "(u8, u16)",
        Some("Given: Converter<App, u8, u16>"),
    );
    check_provider(
        ("CanRead", "LentReader"),
        "(cgp::core::field::types::Life<'static>, u8)",
        Some("Given: LentReader<'static, App, u8>"),
    );
    check_provider(("CanConvert", "Converter"), "u8", None);
    check_provider(("CanShow", "Converter"), "u8", None);
}
