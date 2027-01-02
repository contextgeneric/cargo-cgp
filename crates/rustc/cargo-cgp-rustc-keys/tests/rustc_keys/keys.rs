//! The descriptions of a key on the compiler's context, over types that the compiler built.

use cargo_cgp_facts::{CanDescribeKey as _, CanDescribeKeyByOwnName as _};
use cargo_cgp_wiring_key::WiringKey;

use crate::rustc_keys::support::{trait_named, with_subject};

/// A component whose key is `shop::PricerComponent`, one whose key takes a parameter, and a type
/// beside them.
const SHOP: &str = "pub mod shop {\n\
                    use cgp::prelude::*;\n\
                    #[cgp_component(Pricer)]\n\
                    pub trait CanPrice { fn price(&self) -> u64; }\n\
                    #[cgp_component { name: MoveKey<Item>, provider: Mover }]\n\
                    pub trait CanMove<Item> { fn move_item(&self, item: Item); }\n\
                    pub struct Coin;\n\
                    pub struct Note<'a>(pub &'a str);\n\
                    }";

/// Check that the compiler's context describes the type of `alias` as the key `expected`.
fn check_key(alias: &str, expected: Option<WiringKey>) {
    with_subject(SHOP, alias, |cx, key, alias_did| {
        // The impl decides the wording of a key that is a bare parameter alone, so any definition
        // serves here.
        let described = cx.describe_key_by_own_name(key, alias_did);
        assert_eq!(described, expected, "the key of `{alias}`");
    });
}

// Property: a component's marker, a path, and another type are each described as an entry writes
//   them, without the module that a type is in.
#[test]
fn a_key_reads_as_its_entry_writes_it() {
    let component = WiringKey::Component("PricerComponent".to_owned());
    check_key("Subject = shop::PricerComponent", Some(component));
    let path = WiringKey::Path("@app.PricerComponent".to_owned());
    let alias = "Subject = Path!(@app.shop::PricerComponent)";
    check_key(alias, Some(path));
    for (alias, name) in [
        ("Subject = shop::Coin", "Coin"),
        ("Subject = String", "String"),
        ("Subject = Vec<shop::Coin>", "Vec<Coin>"),
    ] {
        check_key(alias, Some(WiringKey::Type(name.to_owned())));
    }
}

// Property: a parameter reads by its name inside an ordinary type and a path. A lifetime is left
//   out of a reference and reads as `'_` elsewhere. A component's key reads without its arguments.
#[test]
fn a_parameter_in_a_key_reads_by_its_name() {
    for (alias, name) in [
        ("Subject<T> = Vec<T>", "Vec<T>"),
        ("Subject<T, const N: usize> = [T; N]", "[T; N]"),
        ("Subject<'a> = &'a str", "&str"),
        ("Subject<'a> = shop::Note<'a>", "Note<'_>"),
    ] {
        check_key(alias, Some(WiringKey::Type(name.to_owned())));
    }
    let path = WiringKey::Path("@app.Item".to_owned());
    check_key("Subject<Item> = Path!(@app.Item)", Some(path));
    let component = WiringKey::Component("MoveKey".to_owned());
    check_key("Subject<Item> = shop::MoveKey<Item>", Some(component));
}

// Property: the description by shortest paths differs from the one by own names in how a type
//   prints alone. A test's compilation shortens no path, so the type prints with its whole path
//   here.
#[test]
fn a_key_by_shortest_path_keeps_what_tells_a_type_apart() {
    for (alias, expected) in [
        (
            "Subject = shop::PricerComponent",
            Some(WiringKey::Component("PricerComponent".to_owned())),
        ),
        (
            "Subject = Path!(@app.shop::Coin)",
            Some(WiringKey::Path("@app.shop::Coin".to_owned())),
        ),
        (
            "Subject = shop::Coin",
            Some(WiringKey::Type("shop::Coin".to_owned())),
        ),
        (
            "Subject<T> = Option<(T, shop::Coin)>",
            Some(WiringKey::Type(
                "std::option::Option<(T, shop::Coin)>".to_owned(),
            )),
        ),
    ] {
        with_subject(SHOP, alias, |cx, key, alias_did| {
            assert_eq!(
                cx.describe_key(key, alias_did),
                expected,
                "the key of `{alias}`"
            );
        });
    }
}

// Property: a key that covers every key is named by the trait that bounds it, by both descriptions.
#[test]
fn a_key_for_every_key_is_named_by_its_table() {
    let items = "#[cgp_component(Greeter)]\n\
                 pub trait CanGreet { fn greet(&self); }\n\
                 pub struct Any;\n\
                 cgp_namespace! { new ShopNs { GreeterComponent: Any } }\n\
                 pub struct App;\n\
                 delegate_components! { App { namespace ShopNs; } }";
    with_subject(items, "Subject = App", |cx, app, _| {
        let mut entries = cx.tcx.all_impls(trait_named(cx.tcx, "DelegateComponent"));
        let join = entries.find(|&entry| cx.tcx.type_of(entry).skip_binder() == app);
        let join = join.expect("the join is an entry");
        // `DelegateComponent<Key>`: the arguments are `[Self, Key]`.
        let key = cx.tcx.impl_trait_ref(join).skip_binder().args.type_at(1);
        let expected = Some(WiringKey::Blanket("ShopNs".to_owned()));
        assert_eq!(cx.describe_key(key, join), expected);
        assert_eq!(cx.describe_key_by_own_name(key, join), expected);
    });
}
