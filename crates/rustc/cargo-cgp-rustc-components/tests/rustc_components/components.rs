//! The questions on a component's traits and key, answered by the compiler's context.

use cargo_cgp_facts::{
    CanFindBoundType as _, CanFindConsumerTrait as _, CanFindKeyedTrait as _,
    CanFindProviderTrait as _, CanReadAbstractType as _, CanReadComponentKey as _,
    CanReadComponentParams as _,
};
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_span::def_id::DefId;

use crate::rustc_components::support::{ReaderCx, trait_named, with_subject};

/// A component, one whose key takes its parameter, one of an abstract type, a blanket trait that
/// needs a component, and an ordinary trait with a blanket impl.
const SHOP: &str = "#[cgp_component(Greeter)]\n\
                    pub trait CanGreet { fn greet(&self); }\n\
                    #[cgp_component { name: PriceKey<Item>, provider: Pricer }]\n\
                    pub trait CanPrice<Item> { fn price(&self, item: Item); }\n\
                    #[cgp_type]\n\
                    pub trait HasUnitType { type Unit; }\n\
                    #[cgp_fn]\n\
                    #[uses(CanGreet)]\n\
                    pub fn greet_twice(&self) { self.greet(); self.greet(); }\n\
                    pub trait Plain {}\n\
                    impl<T: Clone> Plain for T {}";

/// Each component of [`SHOP`]: its consumer trait, its provider trait, and its key.
const COMPONENTS: [[&str; 3]; 3] = [
    ["CanGreet", "Greeter", "GreeterComponent"],
    ["CanPrice", "Pricer", "PriceKey<Item>"],
    [
        "HasUnitType",
        "UnitTypeProvider",
        "UnitTypeProviderComponent",
    ],
];

/// Run `check` with the compiler's context over [`SHOP`].
fn with_shop(check: impl for<'tcx> FnOnce(ReaderCx<'tcx>) + Send) {
    with_subject(SHOP, "Subject = u8", |cx, _, _| check(cx));
}

/// The name of the trait that a question found.
fn name(cx: ReaderCx<'_>, found: Option<DefId>) -> Option<String> {
    found.map(|trait_did| cx.tcx.item_name(trait_did).to_string())
}

// Property: for every component, each of its two traits leads to the other, and the provider trait
//   to the key.
#[test]
fn the_traits_and_the_key_of_a_component_belong_together() {
    with_shop(|cx| {
        for [consumer, provider, key] in COMPONENTS {
            let consumer_did = trait_named(cx.tcx, consumer);
            let provider_did = trait_named(cx.tcx, provider);
            assert_eq!(cx.provider_trait_of(consumer_did), Some(provider_did));
            assert_eq!(cx.consumer_trait_of(provider_did, None), Some(consumer_did));
            let found = cx.component_key_of(provider_did).expect("the key");
            assert_eq!(with_forced_trimmed_paths!(found.to_string()), key);
        }
    });
}

// Property: a trait that plays another part, or none, has no answer: the other trait of a
//   component, a blanket trait that needs a component, and an ordinary trait.
#[test]
fn another_trait_has_no_part_of_a_component() {
    with_shop(|cx| {
        for other in ["Greeter", "GreetTwice", "Plain", "IsProviderFor"] {
            let found = cx.provider_trait_of(trait_named(cx.tcx, other));
            assert_eq!(name(cx, found), None, "`{other}` as a consumer trait");
        }
        for other in ["CanGreet", "GreetTwice", "Plain", "IsProviderFor"] {
            let other_did = trait_named(cx.tcx, other);
            assert_eq!(cx.component_key_of(other_did), None, "the key of `{other}`");
            let found = cx.consumer_trait_of(other_did, None);
            assert_eq!(name(cx, found), None, "`{other}` as a provider trait");
        }
    });
}

// Property: the check of a component by CGP reads as a provider trait, whose key is its parameter.
#[test]
fn the_check_of_a_component_reads_as_a_provider_trait() {
    with_shop(|cx| {
        let check = trait_named(cx.tcx, "CanUseComponent");
        let key = cx.component_key_of(check).expect("the parameter");
        assert_eq!(key.to_string(), "Component");
    });
}

// Property: the consumer trait that a search skips is not found.
#[test]
fn a_skipped_trait_is_not_found() {
    with_shop(|cx| {
        let consumer = trait_named(cx.tcx, "CanGreet");
        let provider = trait_named(cx.tcx, "Greeter");
        assert_eq!(cx.consumer_trait_of(provider, Some(consumer)), None);
        let other = trait_named(cx.tcx, "CanPrice");
        assert_eq!(cx.consumer_trait_of(provider, Some(other)), Some(consumer));
    });
}

// Property: a key leads to its provider trait, whatever its arguments are, and another type leads
//   to none.
#[test]
fn a_key_leads_to_its_provider_trait() {
    for (key, expected) in [
        ("GreeterComponent", Some("Greeter")),
        ("PriceKey<u8>", Some("Pricer")),
        ("PriceKey<String>", Some("Pricer")),
        ("String", None),
        ("u8", None),
        ("Path!(@app.GreeterComponent)", None),
    ] {
        with_subject(SHOP, &format!("Subject = {key}"), |cx, ty, _| {
            let found = cx.provider_trait_keyed_by(ty);
            assert_eq!(name(cx, found).as_deref(), expected, "the trait of `{key}`");
        });
    }
}

// Property: the parameters are the component's own type parameters in written order, without its
//   lifetimes, and a type that is no key has none.
#[test]
fn the_parameters_are_those_that_the_component_declares() {
    let items = "#[cgp_component(Mover)]\n\
                 pub trait CanMove<'a, Item, Place> {\n\
                 fn move_to(&self, item: &'a Item, place: Place);\n\
                 }\n\
                 #[cgp_component(Greeter)]\n\
                 pub trait CanGreet { fn greet(&self); }";
    for (key, expected) in [
        ("MoverComponent", &["Item", "Place"][..]),
        ("GreeterComponent", &[]),
        ("String", &[]),
    ] {
        with_subject(items, &format!("Subject = {key}"), |cx, ty, _| {
            assert_eq!(
                cx.component_params(ty),
                expected,
                "the parameters of `{key}`"
            );
        });
    }
}

// Property: only the trait of a `#[cgp_type]` has a key as an abstract type. A component with a
//   method, one whose only item is a type that `UseType` cannot give, and an ordinary trait with an
//   associated type have none.
#[test]
fn only_an_abstract_type_has_its_key() {
    let items = "#[cgp_type]\n\
                 pub trait HasUnitType { type Unit; }\n\
                 #[cgp_component(Pricer)]\n\
                 pub trait CanPrice { type Price; fn price(&self) -> Self::Price; }\n\
                 #[cgp_component(CoinProvider)]\n\
                 pub trait HasCoin { type Coin; }\n\
                 pub trait Plain { type Item; }";
    with_subject(items, "Subject = u8", |cx, _, _| {
        let key = |name| {
            let key = cx.abstract_type_key(trait_named(cx.tcx, name));
            key.map(|key| with_forced_trimmed_paths!(key.to_string()))
        };
        let expected = "UnitTypeProviderComponent";
        assert_eq!(key("HasUnitType").as_deref(), Some(expected));
        for other in ["CanPrice", "HasCoin", "Plain", "UnitTypeProvider"] {
            assert_eq!(key(other), None, "the key of `{other}`");
        }
    });
}

// Property: a key leads to the trait and the associated type of its abstract type, and to its short
//   name. A key of `HasType` has no short name.
// Concern: a key with arguments, and one whose arguments are the parameters of an impl, could pass
//   for another type.
// Handled: the key is known by its definition, so each of them has the same answer.
#[test]
fn a_key_leads_to_its_abstract_type() {
    let items = "#[cgp_type]\n\
                 pub trait HasUnitType { type Unit; }\n\
                 #[cgp_type { name: PriceKey<Tag>, provider: PriceTypeProvider }]\n\
                 pub trait HasPriceType<Tag> { type Price; }\n\
                 #[cgp_component(Greeter)]\n\
                 pub trait CanGreet { fn greet(&self); }";
    let price = Some(("HasPriceType", "Price", Some("price_type_provider")));
    for (key, expected) in [
        (
            "Subject = UnitTypeProviderComponent",
            Some(("HasUnitType", "Unit", Some("unit_type_provider"))),
        ),
        ("Subject = PriceKey<u8>", price),
        ("Subject = price_type_provider::Price<String>", price),
        ("Subject<'a, T> = PriceKey<&'a T>", price),
        (
            "Subject = cgp::core::error::ErrorTypeProviderComponent",
            Some(("HasErrorType", "Error", Some("error_type_provider"))),
        ),
        (
            "Subject = cgp::core::types::TypeProviderComponent",
            Some(("HasType", "Type", None)),
        ),
        ("Subject = GreeterComponent", None),
        ("Subject = String", None),
        ("Subject = Path!(@app.UnitTypeProviderComponent)", None),
    ] {
        with_subject(items, key, |cx, ty, _| {
            let name = |item| cx.tcx.item_name(item).to_string();
            let found = cx.bound_type(ty).map(|bound| {
                let module = bound.short_name.map(|alias| {
                    assert_eq!(name(alias), name(bound.assoc), "the short name of `{key}`");
                    name(cx.tcx.parent(alias))
                });
                (name(bound.consumer), name(bound.assoc), module)
            });
            let expected = expected.map(|(consumer, assoc, module)| {
                let module = module.map(str::to_owned);
                (consumer.to_owned(), assoc.to_owned(), module)
            });
            assert_eq!(found, expected, "the abstract type of `{key}`");
        });
    }
}
