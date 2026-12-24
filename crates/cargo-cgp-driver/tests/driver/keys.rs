//! `CanDescribeKeyByOwnName` on the compiler's context, over types that the compiler built.

use cargo_cgp_facts::CanDescribeKeyByOwnName as _;
use cargo_cgp_wiring_key::WiringKey;

use crate::driver::subject::with_subject;

/// A component whose key is `shop::PricerComponent`, and a type beside it.
const SHOP: &str = "pub mod shop {\n\
                    use cgp::prelude::*;\n\
                    #[cgp_component(Pricer)]\n\
                    pub trait CanPrice { fn price(&self) -> u64; }\n\
                    pub struct Coin;\n\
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

// Property: a key that holds a type parameter has no wording.
#[test]
fn a_key_with_a_parameter_has_no_wording() {
    check_key("Subject<T> = Vec<T>", None);
}
