//! What serves a slot whose wired type is no provider, over impls that the compiler collected.

use cargo_cgp_providers::{
    Adapter, CanDecideCoreProviderHint as _, CanFindProvidedComponents as _,
    CanFindWrappingAdapters as _, CanReadAdapters as _, ProvidedComponent,
};
use rustc_middle::ty;
use rustc_middle::ty::print::with_forced_trimmed_paths;

use crate::rustc_providers::support::{ReaderCx, trait_named, with_subject};

/// `Ada` is named and tagged. Types over one parameter provide `Greeter`: `Wrap` and `Strict` for
/// a named or a rare one, `Carry` for any, `Nest` for a tagged one, and `Pair`, `Fixed`, and
/// `Count` in forms that adapt nothing. `Waver` has four adapters, and `Shower` one with two impls.
const ADAPTERS: &str = "use std::marker::PhantomData;\n\
                        #[cgp_component(Greeter)]\n\
                        pub trait CanGreet { fn greet(&self); }\n\
                        #[cgp_component(Waver)]\n\
                        pub trait CanWave { fn wave(&self); }\n\
                        #[cgp_component(Shower)]\n\
                        pub trait CanShow<T> { fn show(&self, value: T); }\n\
                        pub trait Named {}\n\
                        pub trait Rare {}\n\
                        pub trait Tagged {}\n\
                        pub struct App;\n\
                        pub struct Ada;\n\
                        impl Named for Ada {}\n\
                        impl Tagged for Ada {}\n\
                        pub struct Wrap<P>(pub PhantomData<P>);\n\
                        pub struct Strict<P>(pub PhantomData<P>);\n\
                        pub struct Carry<P>(pub PhantomData<P>);\n\
                        pub struct Nest<P>(pub PhantomData<P>);\n\
                        pub struct Pair<P, Q>(pub PhantomData<(P, Q)>);\n\
                        pub struct Fixed<P>(pub PhantomData<P>);\n\
                        pub struct Count<const N: usize>;\n\
                        impl<P> Tagged for Nest<P> {}\n\
                        #[cgp_impl(Wrap<P>)]\n\
                        impl<P: Named> Greeter { fn greet(&self) {} }\n\
                        #[cgp_impl(Strict<P>)]\n\
                        impl<P: Rare> Greeter { fn greet(&self) {} }\n\
                        #[cgp_impl(Carry<P>)]\n\
                        impl<P> Greeter { fn greet(&self) {} }\n\
                        #[cgp_impl(Nest<P>)]\n\
                        impl<P: Tagged> Greeter { fn greet(&self) {} }\n\
                        #[cgp_impl(Pair<P, P>)]\n\
                        impl<P: Named> Greeter { fn greet(&self) {} }\n\
                        #[cgp_impl(Fixed<Ada>)]\n\
                        impl Greeter where Ada: Named { fn greet(&self) {} }\n\
                        #[cgp_impl(Count<N>)]\n\
                        impl<const N: usize> Greeter { fn greet(&self) {} }\n\
                        #[cgp_impl(Wrap<P>)]\n\
                        impl<P: Named> Waver { fn wave(&self) {} }\n\
                        #[cgp_impl(Nest<P>)]\n\
                        impl<P: Named> Waver { fn wave(&self) {} }\n\
                        #[cgp_impl(Carry<P>)]\n\
                        impl<P: Named> Waver { fn wave(&self) {} }\n\
                        #[cgp_impl(Fixed<P>)]\n\
                        impl<P: Named> Waver { fn wave(&self) {} }\n\
                        #[cgp_impl(Wrap<P>)]\n\
                        impl<P: Named> Shower<u8> { fn show(&self, _value: u8) {} }\n\
                        #[cgp_impl(Wrap<P>)]\n\
                        impl<P: Named> Shower<u16> { fn show(&self, _value: u16) {} }\n\
                        pub trait Plain<Context> {}\n\
                        impl<P: Named, Context> Plain<Context> for Wrap<P> {}";

/// Run `check` with the obligation that the first type of `types` implements the trait `name` for
/// the others.
fn with_obligation(
    items: &str,
    name: &str,
    types: &str,
    check: impl for<'tcx> FnOnce(ReaderCx<'tcx>, ty::TraitRef<'tcx>) + Send,
) {
    // A type `Unknown` in the list is a parameter of the alias.
    let params = if types.contains("Unknown") {
        "<Unknown>"
    } else {
        ""
    };
    with_subject(
        items,
        &format!("Subject{params} = ({types},)"),
        |cx, tuple, _| {
            let trait_did = trait_named(cx.tcx, name);
            let parent = ty::TraitRef::new(cx.tcx, trait_did, tuple.tuple_fields().iter());
            check(cx, parent);
        },
    );
}

/// Check the adapters that make the first of `types` implement the trait `name` for the others.
fn check_adapters(name: &str, types: &str, expected: &[&str]) {
    with_obligation(ADAPTERS, name, types, |cx, parent| {
        let expected: Vec<_> = expected
            .iter()
            .map(|&ty| Adapter {
                ty: ty.to_owned(),
                import: ty.split_once('<').map(|(name, _)| format!("crate::{name}")),
            })
            .collect();
        let found = cx.wrapping_adapters(parent);
        assert_eq!(found, expected, "`{name}` for `{types}`");
    });
}

// Property: an adapter is a type over one parameter that its impl bounds by a trait, and that the
//   solver confirms over the wired type. Each comes with its import.
#[test]
fn an_adapter_is_confirmed_for_the_wired_type() {
    check_adapters("Greeter", "Ada, App", &["Wrap<Ada>", "Nest<Ada>"]);
    check_adapters("Greeter", "u8, App", &[]);
}

// Property: a type is not wrapped in itself, although the solver would confirm it.
#[test]
fn a_type_is_no_adapter_of_itself() {
    check_adapters("Greeter", "Nest<u8>, App", &[]);
}

// Property: `UseType` is told by its definition, among the adapters of an abstract type with a
//   bound. A type of the program with its name is another one, and so is CGP's `WithProvider`.
#[test]
fn use_type_is_told_by_its_definition() {
    let items = "use core::marker::PhantomData;
        #[cgp_type] pub trait HasUnitType { type Unit: Copy; }
        pub mod own { pub struct UseType<T>(pub core::marker::PhantomData<T>); }
        #[cgp_impl(own::UseType<T>)]
        impl<T: Copy> UnitTypeProvider { type Unit = T; }
        pub struct Marker(pub PhantomData<u8>);";
    with_subject(items, "Subject = Marker", |cx, _, _| {
        let adapters = cx.adapters_to(trait_named(cx.tcx, "UnitTypeProvider"));
        let mut told: Vec<(bool, bool)> = adapters
            .into_iter()
            .map(|adapter| (adapter.is_local(), cx.is_use_type(adapter)))
            .collect();
        told.sort_unstable();
        assert_eq!(told, [(false, false), (false, true), (true, false)]);
    });
}

// Property: at most three adapters are named, in the order of their impls, and each once, however
//   many impls it has.
#[test]
fn adapters_are_few_and_distinct() {
    check_adapters(
        "Waver",
        "Ada, App",
        &["Wrap<Ada>", "Nest<Ada>", "Carry<Ada>"],
    );
    check_adapters("Shower", "Ada, App, u8", &["Wrap<Ada>"]);
}

// Property: nothing adapts a type to an ordinary trait, or for a context that is not known.
#[test]
fn no_adapter_serves_an_ordinary_trait_or_an_unknown_context() {
    check_adapters("Plain", "Ada, App", &[]);
    check_adapters("Greeter", "Ada, Unknown", &[]);
}

/// `SayBye` provides `Farewell` for `App` and `Shower` for every context. It also implements the
/// ordinary trait `Plain`. `SayAll` provides every component without a parameter.
const COMPONENTS: &str = "#[cgp_component(Greeter)]\n\
                          pub trait CanGreet { fn greet(&self); }\n\
                          #[cgp_component(Farewell)]\n\
                          pub trait CanPart { fn part(&self); }\n\
                          #[cgp_component(Waver)]\n\
                          pub trait CanWave { fn wave(&self); }\n\
                          #[cgp_component(Bower)]\n\
                          pub trait CanBow { fn bow(&self); }\n\
                          #[cgp_component(Nodder)]\n\
                          pub trait CanNod { fn nod(&self); }\n\
                          #[cgp_component(Shower)]\n\
                          pub trait CanShow<T> { fn show(&self, value: T); }\n\
                          pub struct App;\n\
                          pub struct Other;\n\
                          #[cgp_impl(new SayBye)]\n\
                          impl Farewell for App { fn part(&self) {} }\n\
                          #[cgp_impl(SayBye)]\n\
                          impl<T> Shower<T> { fn show(&self, _value: T) {} }\n\
                          pub trait Plain<Context> {}\n\
                          impl<Context> Plain<Context> for SayBye {}\n\
                          #[cgp_impl(new SayAll)]\n\
                          impl Greeter { fn greet(&self) {} }\n\
                          #[cgp_impl(SayAll)]\n\
                          impl Farewell { fn part(&self) {} }\n\
                          #[cgp_impl(SayAll)]\n\
                          impl Waver { fn wave(&self) {} }\n\
                          #[cgp_impl(SayAll)]\n\
                          impl Bower { fn bow(&self) {} }\n\
                          #[cgp_impl(SayAll)]\n\
                          impl Nodder { fn nod(&self) {} }";

/// Check the components that the first of `types` provides beside the trait `name`.
fn check_components(name: &str, types: &str, expected: &[&str]) {
    with_obligation(COMPONENTS, name, types, |cx, parent| {
        let expected: Vec<_> = expected
            .iter()
            .map(|&provider_trait| ProvidedComponent {
                provider_trait: provider_trait.to_owned(),
                component: format!("{provider_trait}Component"),
            })
            .collect();
        let found = with_forced_trimmed_paths!(cx.provided_components(parent));
        assert_eq!(found, expected, "`{name}` for `{types}`");
    });
}

// Property: a component is named when it has no parameter and the solver confirms the provider for
//   the same context.
#[test]
fn a_provided_component_is_confirmed_for_the_context() {
    check_components("Greeter", "SayBye, App", &["Farewell"]);
    check_components("Greeter", "SayBye, Other", &[]);
}

// Property: the component of the obligation itself is not named, and at most three are.
#[test]
fn provided_components_are_few_and_others() {
    check_components("Farewell", "SayBye, App", &[]);
    check_components("Greeter", "SayAll, App", &["Farewell", "Waver", "Bower"]);
}

// Property: nothing is named for a context that is not known, or for an obligation without one.
#[test]
fn no_component_is_named_without_a_known_context() {
    check_components("Greeter", "SayAll, Unknown", &[]);
    check_components("CanGreet", "SayAll", &[]);
}

/// Traits of a provider trait's form that no macro wrote: `Bare` without any impl, and `Routed`
/// with one for `RedirectLookup`. `Greeter` is a component.
const CORE: &str = "use cgp::core::component::{RedirectLookup, UseDispatch};\n\
                    #[cgp_component(Greeter)]\n\
                    pub trait CanGreet { fn greet(&self); }\n\
                    pub struct App;\n\
                    pub trait Bare<Context, T> {}\n\
                    pub trait Routed<Context, T> {}\n\
                    impl<Context, Path, T> Routed<Context, T> for RedirectLookup<Context, Path> {}";

/// Check that no core provider's fix serves the first of `types` where the trait `name` is needed.
fn check_no_hint(name: &str, types: &str) {
    with_obligation(CORE, name, types, |cx, parent| {
        assert_eq!(
            cx.core_provider_hint(parent),
            None,
            "`{name}` for `{types}`"
        );
    });
}

// Property: `UseDelegate` gets no fix on a trait that `open` cannot route, for lack of an impl for
//   `RedirectLookup` or of a key.
#[test]
fn a_delegate_table_needs_a_trait_that_open_can_route() {
    check_no_hint("Bare", "UseDelegate<App>, App, u8");
    check_no_hint("Routed", "UseDelegate<App>, App, u8");
}

// Property: `UseDispatch` gets no fix on a trait without a consumer trait to put the attribute on.
#[test]
fn a_dispatch_needs_a_consumer_trait() {
    check_no_hint("Bare", "UseDispatch, App, u8");
}

// Property: a type that is no struct gets no fix, and neither does an obligation on a context that
//   is not known.
#[test]
fn no_fix_serves_a_primitive_or_an_unknown_context() {
    check_no_hint("Greeter", "u8, App");
    check_no_hint("Greeter", "UseDispatch, Unknown");
}
