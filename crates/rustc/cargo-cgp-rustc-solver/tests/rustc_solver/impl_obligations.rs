//! `CanReadImplObligations` and `CanReadTraitRef` on the compiler's context, over impls that the
//! compiler collected.

use cargo_cgp_facts::{CanReadImplObligations as _, CanReadTraitRef as _};
use cargo_cgp_rustc_solver::{has_instance, impl_accepts};
use cargo_cgp_rustc_testing::{bound_on, definition_of, with_expanded_tcx, with_tcx};
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_middle::ty::{self, TypeVisitableExt as _, Upcast as _};

use crate::rustc_solver::support::{ReaderCx, obligation, trait_named, with_subject};

/// `Store` is priced by an impl of its own, and any other type by the impl for a parameter. Nothing
/// is `IsLost`. The impls of the other traits have no bound, a lifetime, a bound over every
/// lifetime, and a parameter that only an associated type settles, which `u8` does not have.
const SHOP: &str = "pub trait IsPriced {}\n\
                    pub trait IsSold {}\n\
                    pub trait IsLost {}\n\
                    pub trait HasUnit { type Unit; }\n\
                    pub struct App;\n\
                    impl HasUnit for App { type Unit = u64; }\n\
                    pub struct Store<T>(pub T);\n\
                    impl<T> IsPriced for Store<T>\n\
                    where Vec<T>: IsSold, T: HasUnit + Iterator<Item = u8>, T::Unit: IsSold {}\n\
                    impl<T: IsSold> IsPriced for T {}\n\
                    pub trait IsLent<T> {}\n\
                    impl<'a, T: ?Sized> IsLent<&'a T> for App where &'a T: IsSold {}\n\
                    pub trait IsKept {}\n\
                    impl IsKept for App {}\n\
                    pub trait IsHeld {}\n\
                    impl<T> IsHeld for T where T: for<'a> IsLent<&'a str> {}\n\
                    pub trait IsOpen {}\n\
                    impl<T: HasUnit<Unit = U>, U: IsSold> IsOpen for Store<T> {}";

/// Check the bounds of the impl for the trait `name` over the types of the tuple `types`, as the
/// compiler prints them.
fn check_bounds(name: &str, types: &str, expected: Option<&[&str]>) {
    with_subject(SHOP, &format!("Subject = ({types},)"), |cx, tuple, _| {
        let bound = obligation(cx, name, tuple.tuple_fields());
        let found = cx.impl_obligations(ty::Binder::dummy(bound).upcast(cx.tcx));
        let print = |bound: &ty::PolyTraitClause<'_>| with_forced_trimmed_paths!(bound.to_string());
        let shown = found.map(|bounds| bounds.iter().map(print).collect::<Vec<_>>());
        let expected = expected.map(<[&str]>::to_vec);
        let shown = shown
            .as_ref()
            .map(|bounds| bounds.iter().map(String::as_str).collect());
        assert_eq!(shown, expected, "`{name}` of `{types}`");
    });
}

// Property: the bounds are those of the impl for the types, in the program's order apart from one
//   with a constraint on an associated type, which comes first. The impl for the type itself is
//   read, also where its bounds do not hold, and the one for a parameter for any other type.
#[test]
fn an_obligation_has_the_bounds_of_its_impl() {
    let store = [
        "App: Iterator",
        "Vec<App>: IsSold",
        "App: HasUnit",
        "App: Sized",
        "u64: IsSold",
    ];
    check_bounds("IsPriced", "Store<App>", Some(&store));
    check_bounds("IsPriced", "u8", Some(&["u8: Sized", "u8: IsSold"]));
}

// Property: an impl without a bound has none, which is another answer than that of no impl.
#[test]
fn an_impl_without_a_bound_is_not_a_missing_impl() {
    check_bounds("IsKept", "App", Some(&[]));
    check_bounds("IsLost", "App", None);
    check_bounds("IsKept", "u8", None);
}

// Property: lifetimes are erased from a bound, and those that it is generic over stay in it.
#[test]
fn a_bound_loses_its_lifetimes() {
    check_bounds(
        "IsLent",
        "App, &'static u8",
        Some(&["u8: MetaSized", "&u8: IsSold"]),
    );
    check_bounds("IsHeld", "App", Some(&["App: Sized", "App: IsLent<&str>"]));
    with_subject(SHOP, "Subject = (App,)", |cx, tuple, _| {
        let held = obligation(cx, "IsHeld", tuple.tuple_fields());
        let bounds = cx.impl_obligations(ty::Binder::dummy(held).upcast(cx.tcx));
        let lent = *bounds.expect("an impl").last().expect("a bound");
        assert_eq!(lent.bound_vars().len(), 1, "{lent:?}");
        // The bound is generic over a lifetime itself, which the bounds of its impl do not keep.
        let inner = cx.impl_obligations(lent).expect("an impl");
        let sold = *inner.last().expect("a bound");
        assert_eq!(sold.bound_vars().len(), 0, "{sold:?}");
        assert_eq!(sold.def_id(), trait_named(cx.tcx, "IsSold"));
        let asked = cx.trait_ref_of(lent);
        assert_eq!(asked.def_id, trait_named(cx.tcx, "IsLent"));
        assert_eq!(asked.self_ty(), tuple.tuple_fields()[0]);
    });
}

// Property: a parameter that an associated type settles is that type, and it stays open where the
//   type has none.
#[test]
fn an_unsettled_parameter_stays_open() {
    let settled = ["App: HasUnit", "u64: Sized", "App: Sized", "u64: IsSold"];
    check_bounds("IsOpen", "Store<App>", Some(&settled));
    with_subject(SHOP, "Subject = (Store<u8>,)", |cx, tuple, _| {
        let open = obligation(cx, "IsOpen", tuple.tuple_fields());
        let bounds = cx.impl_obligations(ty::Binder::dummy(open).upcast(cx.tcx));
        let sold = *bounds.expect("an impl").last().expect("a bound");
        let asked = cx.trait_ref_of(sold);
        assert_eq!(asked.def_id, trait_named(cx.tcx, "IsSold"));
        assert!(matches!(asked.self_ty().kind(), ty::Placeholder(_)));
    });
}

// Concern: the bound of an open type can hold a lifetime that the impl leaves to inference, as the
//   key of a table does that a component with a lifetime is looked up by. Asking for an associated
//   type of the open type in another inference context then fails on the lifetime's variable.
// Handled: the lifetimes are erased before the type crosses. The bound stays open.
#[test]
fn a_bound_of_an_open_type_may_hold_a_lifetime() {
    let items = "pub trait HasUnit { type Unit; }\n\
                 pub struct Key<'a>(pub &'a u8);\n\
                 pub trait HasEntry<K> { type Entry; }\n\
                 pub trait IsRead<'a> {}\n\
                 impl<'a, T: HasEntry<Key<'a>>> IsRead<'a> for T where T::Entry: IsRead<'a> {}\n\
                 pub trait IsOpen {}\n\
                 pub struct Store<T>(pub T);\n\
                 impl<T: HasUnit<Unit = U>, U: IsRead<'static>> IsOpen for Store<T> {}";
    with_subject(items, "Subject = (Store<u8>,)", |cx, tuple, _| {
        let open = obligation(cx, "IsOpen", tuple.tuple_fields());
        let bounds = cx.impl_obligations(ty::Binder::dummy(open).upcast(cx.tcx));
        let read = *bounds.expect("an impl").last().expect("a bound");
        assert!(matches!(
            cx.trait_ref_of(read).self_ty().kind(),
            ty::Placeholder(_)
        ));
        let below = cx.impl_obligations(read).expect("an impl");
        let traits: Vec<_> = below.iter().map(|bound| bound.def_id()).collect();
        assert!(traits.contains(&trait_named(cx.tcx, "HasEntry")));
        assert!(traits.contains(&trait_named(cx.tcx, "IsRead")));
    });
}

/// A component of each kind, with three contexts. `Lost` is a key that nothing declares, in the
/// table of each context and in the nested table `Shows`. `Other` has the unresolved key alone.
/// Every key of `Parts` resolves, and it has no entry for `GreeterComponent`.
const WIRED_BESIDE_ERROR: &str = "use cgp::prelude::*;
    use cgp::core::component::RedirectLookup;
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
    #[cgp_impl(new GreetHello)]
    impl Greeter { fn greet(&self) {} }
    #[cgp_component(Shower)]
    #[derive_delegate(UseDelegate<T>)]
    pub trait CanShow<T> { fn show(&self, value: &T); }
    #[cgp_impl(new ShowAny)]
    impl<T> Shower<T> { fn show(&self, value: &T) {} }
    pub struct App;
    delegate_components! { App {
        Lost: GreetHello,
        GreeterComponent: GreetHello,
        @app.greeter: GreetHello,
        ShowerComponent: UseDelegate<new Shows { Lost: ShowAny, u8: ShowAny }>,
    } }
    pub struct Other;
    delegate_components! { Other { Lost: GreetHello } }
    pub struct Parts;
    delegate_components! { Parts { ShowerComponent: ShowAny } }
    pub struct ShowByte;
    pub struct Opened;
    delegate_components! { Opened {
        open ShowerComponent;
        @ShowerComponent.Lost: ShowAny,
        @ShowerComponent.u8: ShowByte,
        @ShowerComponent.u16: ShowAny,
    } }
";

// Property: the bounds of the impl that looks a provider up name that provider, also beside an
//   unresolved key of the table, and the error type where the table has no entry for the lookup,
//   also where the unresolved key is in another table.
// Relies on: the properties of `delegate_beside_error`, whose cases are not repeated here.
// Concern: the key of a component with parameters is an associated type, the path with the
//   parameters behind it, which could fit every entry while it is not reduced.
// Handled: the look-up is normalized before its entries are compared.
// Reaches: each type is one of the three whose impl reads a table, and the clause on the provider
//   is the one of the provider trait itself.
#[test]
fn a_lookup_names_its_provider_beside_an_unresolved_key() {
    for (provider_trait, types, provider) in [
        ("Greeter", "App, App", "GreetHello"),
        ("Greeter", "Other, Other", "{type error}"),
        ("Greeter", "Parts, App", "{type error}"),
        (
            "Greeter",
            "RedirectLookup<App, Path!(@app.greeter)>, App",
            "GreetHello",
        ),
        (
            "Shower",
            "RedirectLookup<Opened, Path!(@ShowerComponent)>, Opened, u8",
            "ShowByte",
        ),
        (
            "Shower",
            "RedirectLookup<Opened, Path!(@ShowerComponent)>, Opened, u32",
            "{type error}",
        ),
        ("Shower", "UseDelegate<Shows>, App, u8", "ShowAny"),
        ("Shower", "UseDelegate<Shows>, App, u16", "{type error}"),
    ] {
        let program = format!("{WIRED_BESIDE_ERROR}pub type Asked = ({types});");
        with_expanded_tcx(&program, |tcx| {
            let asked = tcx.type_of(definition_of(tcx, "Asked"));
            let asked = asked.instantiate_identity().skip_norm_wip().tuple_fields();
            let bound = ty::Binder::dummy(bound_on(tcx, provider_trait, asked));
            let bounds = ReaderCx { tcx }.impl_obligations(bound.upcast(tcx));
            let trait_did = trait_named(tcx, provider_trait);
            let named = bounds.expect("an impl").into_iter();
            let named = named.filter(|bound| bound.def_id() == trait_did);
            let named = named
                .map(|bound| with_forced_trimmed_paths!(bound.self_ty().skip_binder().to_string()));
            assert_eq!(named.collect::<Vec<_>>(), [provider], "{types}");
        });
    }
}

/// Providers that name the type `Foo` of a context in a bound, in each of the two forms, with
/// contexts that choose `Foo` in several ways. `Lost` is a key that nothing declares, beside the
/// choice of `Foo`, and in `Misspelled` in place of its key.
const TYPED_BESIDE_ERROR: &str = "use cgp::prelude::*;
    use cgp::core::component::{DelegateComponent, UseContext};
    use cgp::core::types::WithDelegatedType;
    #[cgp_type]
    pub trait HasFooType { type Foo; }
    #[cgp_type]
    pub trait HasBarType { type Bar; }
    #[cgp_component(Shower)]
    pub trait CanShow<T> { fn show(&self, value: Option<&T>); }
    #[cgp_impl(new ShowAny)]
    impl<T> Shower<T> { fn show(&self, value: Option<&T>) {} }
    pub struct ByProjection;
    impl<C: HasFooType + CanShow<Vec<<C as HasFooType>::Foo>>> Asks<C> for ByProjection {}
    pub struct ByBinding;
    impl<C: HasFooType<Foo = T> + CanShow<Vec<T>>, T> Asks<C> for ByBinding {}
    pub trait Asks<C> {}
    pub struct Types;
    delegate_components! { Types { FooTypeProviderComponent: UseType<u8> } }
    pub struct App;
    delegate_components! { App { Lost: ShowAny, FooTypeProviderComponent: UseType<u8> } }
    pub struct Grouped;
    delegate_components! { Grouped { Lost: ShowAny, FooTypeProviderComponent: Types } }
    pub struct Listed;
    delegate_components! { Listed { FooTypeProviderComponent: u8 } }
    pub struct Delegated;
    delegate_components! { Delegated {
        Lost: ShowAny,
        FooTypeProviderComponent: WithDelegatedType<Listed>,
    } }
    pub struct Nested;
    delegate_components! { Nested {
        Lost: ShowAny,
        FooTypeProviderComponent: UseType<<Nested as HasBarType>::Bar>,
        BarTypeProviderComponent: UseType<u8>,
    } }
    pub struct Misspelled;
    delegate_components! { Misspelled { Lost: UseType<u8> } }
    pub struct Undeclared;
    delegate_components! { Undeclared { Lost: ShowAny, FooTypeProviderComponent: UseType<Gone> } }
    pub struct Endless;
    delegate_components! { Endless { Lost: ShowAny, FooTypeProviderComponent: UseContext } }
    pub struct OfItself;
    delegate_components! { OfItself {
        Lost: ShowAny,
        FooTypeProviderComponent: UseType<<OfItself as HasFooType>::Foo>,
    } }
    pub struct OfItsProvider;
    delegate_components! { OfItsProvider {
        Lost: ShowAny,
        FooTypeProviderComponent:
            UseType<<OfItsProvider as DelegateComponent<FooTypeProviderComponent>>::Delegate>,
    } }
";

// Property: a bound names the abstract type that a context chooses, also beside an unresolved key,
//   in both forms in which a provider writes it. It is the error type where only the unresolved key
//   could choose the type, or where the chosen type does not resolve.
// Relies on: the properties of `delegate_beside_error`.
// Concern: an abstract type that leads back to itself could be followed without an end.
// Handled: a type that is met below itself stays open.
#[test]
fn a_bound_names_its_abstract_type_beside_an_unresolved_key() {
    for (context, shown) in [
        ("App", Some("Vec<u8>")),
        ("Grouped", Some("Vec<u8>")),
        ("Delegated", Some("Vec<u8>")),
        ("Nested", Some("Vec<u8>")),
        ("Misspelled", Some("Vec<{type error}>")),
        ("Undeclared", Some("Vec<{type error}>")),
        ("Endless", None),
        ("OfItself", None),
        ("OfItsProvider", None),
    ] {
        for provider in ["ByProjection", "ByBinding"] {
            let program = format!("{TYPED_BESIDE_ERROR}pub type Asked = ({provider}, {context});");
            with_expanded_tcx(&program, |tcx| {
                let asked = tcx.type_of(definition_of(tcx, "Asked"));
                let asked = asked.instantiate_identity().skip_norm_wip().tuple_fields();
                let bound = ty::Binder::dummy(bound_on(tcx, "Asks", asked));
                let bounds = ReaderCx { tcx }.impl_obligations(bound.upcast(tcx));
                let shower = trait_named(tcx, "CanShow");
                let mut bounds = bounds.expect("an impl").into_iter();
                let bound = bounds.find(|bound| bound.def_id() == shower);
                let args = bound.expect("the bound").skip_binder().trait_ref.args;
                let found = with_forced_trimmed_paths!(args.type_at(1).to_string());
                match shown {
                    Some(shown) => assert_eq!(found, shown, "{provider} of {context}"),
                    None => assert!(args.has_placeholders(), "{provider} of {context}: {found}"),
                }
            });
        }
    }
}

// Property: a bound names the associated type of any component beside an unresolved key, such as
//   the output of a method, and not the abstract types alone.
#[test]
fn a_bound_names_the_output_of_a_component_beside_an_unresolved_key() {
    let program = "use cgp::prelude::*;
        #[cgp_component(Counter)]
        pub trait CanCount<T> { type Count; fn count(&self, value: &T) -> Self::Count; }
        #[cgp_impl(new CountBytes)]
        impl Counter<u8> { type Count = u32; fn count(&self, value: &u8) -> u32 { 0 } }
        pub trait IsShown<T> {}
        pub trait Asks<C> {}
        pub struct ByCount;
        impl<C: CanCount<u8, Count = N> + IsShown<N>, N> Asks<C> for ByCount {}
        pub struct App;
        delegate_components! { App { Lost: UseType<u8>, CounterComponent: CountBytes } }
        pub type Asked = (ByCount, App);";
    with_expanded_tcx(program, |tcx| {
        let asked = tcx.type_of(definition_of(tcx, "Asked"));
        let asked = asked.instantiate_identity().skip_norm_wip().tuple_fields();
        let bound = ty::Binder::dummy(bound_on(tcx, "Asks", asked));
        let bounds = ReaderCx { tcx }.impl_obligations(bound.upcast(tcx));
        let shown = trait_named(tcx, "IsShown");
        let mut bounds = bounds.expect("an impl").into_iter();
        let bound = bounds.find(|bound| bound.def_id() == shown);
        let bound = bound.expect("the bound").skip_binder().trait_ref;
        assert_eq!(bound.args.type_at(1), tcx.types.u32);
    });
}

// Property: an impl takes a type at a place when some types for its own parameters give that type
//   there, one for each parameter. An associated type is the type that it stands for, and any type
//   where the rest of the argument does not settle its parameter. Bounds do not count.
#[test]
fn an_impl_takes_the_types_that_its_parameters_allow() {
    let items = "pub trait IsKept<T> {}\n\
                 pub trait HasUnit { type Unit; }\n\
                 pub struct App;\n\
                 impl HasUnit for App { type Unit = u64; }\n\
                 pub struct Pair<T, U>(pub T, pub U);\n\
                 impl<T: Copy> IsKept<(T, <App as HasUnit>::Unit)> for Pair<T, T> {}\n\
                 pub struct Open<T>(pub T);\n\
                 impl<T: HasUnit> IsKept<T::Unit> for Open<T> {}";
    for (types, takes_self, takes_argument) in [
        ("Pair<u8, u8>, (u8, u64)", true, true),
        ("Pair<String, String>, (String, u64)", true, true),
        ("Pair<u8, u16>, (u8, u16)", false, false),
        ("Open<App>, String", true, true),
    ] {
        with_subject(items, &format!("Subject = ({types})"), |cx, tuple, _| {
            let [ty, argument] = tuple.tuple_fields()[..] else {
                panic!("the alias has two types");
            };
            let kept = trait_named(cx.tcx, "IsKept");
            let impl_did = cx
                .tcx
                .all_impls(kept)
                .find(|&did| {
                    let own = cx.tcx.type_of(did).skip_binder();
                    own.ty_adt_def() == ty.ty_adt_def()
                })
                .expect("the impl for the type");
            assert_eq!(impl_accepts(cx.tcx, impl_did, 0, ty), takes_self, "{types}");
            let found = impl_accepts(cx.tcx, impl_did, 1, argument);
            assert_eq!(found, takes_argument, "{types}");
        });
    }
}

/// The settled types that the test of `has_instance` asks for.
const EVERY_TYPE: &[&str] = &[
    "string",
    "bytes",
    "three",
    "equal",
    "mixed",
    "borrowed",
    "labeled",
    "strings",
    "own",
    "own_items",
];

// Property: the postcondition of `has_instance`, and the claim before it. The parameters of the
//   type are chosen, and those of the required type, in its own definition, are not.
#[test]
fn a_type_has_the_instances_that_its_parameters_give() {
    let items = "
        pub trait HasUnit { type Unit; }
        pub struct App;
        impl HasUnit for App { type Unit = String; }
        pub fn vector<T>(value: Vec<T>) {}
        pub fn array<T, const N: usize>(value: [T; N]) {}
        pub fn pair<T>(value: (T, T)) {}
        pub fn copied<T: Copy>(value: T) {}
        pub fn lent<'a, T>(value: (&'a str, T)) where 'a: 'a {}
        pub fn unit<T: HasUnit>(value: T::Unit) {}
        pub fn units<T: HasUnit>(value: Vec<T::Unit>) {}
        pub fn beside<T>(value: (T, <App as HasUnit>::Unit)) {}
        pub mod required {
            use super::{App, HasUnit};
            pub fn string(value: String) {}
            pub fn bytes(value: Vec<u8>) {}
            pub fn three(value: [u8; 3]) {}
            pub fn equal(value: (u8, u8)) {}
            pub fn mixed(value: (u8, u16)) {}
            pub fn borrowed(value: (&'static str, u8)) {}
            pub fn labeled(value: (u8, <App as HasUnit>::Unit)) {}
            pub fn strings(value: (String, String)) {}
            pub fn own<U>(value: U) {}
            pub fn own_items<U>(value: Vec<U>) {}
            pub fn open<U: HasUnit>(value: U::Unit) {}
        }";
    with_tcx(items, |tcx| {
        let input = |function: &str| {
            let function_did = definition_of(tcx, function);
            let sig = tcx.fn_sig(function_did).instantiate_identity();
            let ty = sig.skip_norm_wip().skip_binder().inputs()[0];
            (function_did, ty)
        };
        // The required types that some choice gives. Every type has `open`, which is not settled.
        for (function, given) in [
            ("vector", &["bytes", "own_items"][..]),
            ("array", &["three"]),
            ("pair", &["equal", "strings"]),
            ("copied", EVERY_TYPE),
            ("lent", &["borrowed"]),
            ("unit", EVERY_TYPE),
            ("units", &["bytes", "own_items"]),
            ("beside", &["labeled", "strings"]),
        ] {
            let (definition, ty) = input(function);
            let all = EVERY_TYPE.iter().chain(&["open"]).copied();
            let found = all.filter(|required| {
                let (_, required) = input(&format!("required::{required}"));
                has_instance(tcx, definition, ty, required)
            });
            let found: Vec<_> = found.collect();
            assert_eq!(found, [given, &["open"]].concat(), "`{ty}`");
        }
    });
}
