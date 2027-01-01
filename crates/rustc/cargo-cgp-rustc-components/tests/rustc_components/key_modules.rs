//! The modules that `#[cgp_type]` writes for a key, over keys of a program and of `cgp`.

use cargo_cgp_rustc_components::{key_modules, key_modules_by_name};

use crate::rustc_components::support::with_subject;

/// Check the private module, the public module, and the short name of the struct `key` in a program
/// with `items`, each as the last name of its path. The short name leads to the same modules.
#[track_caller]
fn check_module(items: &str, key: &str, expected: Option<(&str, &str, &str)>) {
    with_subject(items, &format!("Subject = {key}"), |cx, ty, _| {
        let key_did = ty.ty_adt_def().expect("the key is a struct").did();
        let found = key_modules(cx.tcx, key_did);
        let names = found.map(|own| {
            let name = |item| cx.tcx.item_name(item).to_string();
            (
                name(own.private_module),
                name(own.public_module),
                name(own.short_name),
            )
        });
        let expected =
            expected.map(|(around, module, name)| (around.into(), module.into(), name.into()));
        assert_eq!(names, expected, "the modules of `{key}` with `{items}`");
        if let Some(own) = found {
            assert_eq!(
                key_modules_by_name(cx.tcx, own.short_name),
                found,
                "`{key}`"
            );
        }
    });
}

// Property: a key that `#[cgp_type]` declares has its modules and its short name, in this crate and
//   in another, whatever arguments the key has and whatever the two traits are called.
#[test]
fn the_key_of_an_abstract_type_has_its_modules() {
    check_module(
        "#[cgp_type]\n\
         pub trait HasScalarType { type Scalar; }",
        "ScalarTypeProviderComponent",
        Some(("__has_scalar_type", "scalar_type_provider", "Scalar")),
    );
    check_module(
        "#[cgp_type]\n\
         pub trait HasValueType<Tag> { type Value; }\n\
         #[cgp_type(ProvideCoin)]\n\
         pub trait HasCoin { type Coin; }",
        "ProvideCoinComponent",
        Some(("__has_coin", "provide_coin", "Coin")),
    );
    check_module(
        "#[cgp_type { name: PriceKey<Tag>, provider: PriceTypeProvider }]\n\
         pub trait HasPriceType<Tag> { type Price; }",
        "PriceKey<u8>",
        Some(("__has_price_type", "price_type_provider", "Price")),
    );
    check_module(
        "",
        "cgp::core::error::ErrorTypeProviderComponent",
        Some(("__has_error_type", "error_type_provider", "Error")),
    );
}

// Property: each of the facts is needed: the marker, the alias of the key itself in a module beside
//   it, and the re-exports of the key and of that module around both. A component that is no
//   abstract type, and the key of `HasType`, stand beside their traits.
// Concern: a program's own trait can be called `IsTypeComponent`.
// Handled: the marker is the trait that `cgp` defines.
#[test]
fn another_struct_has_no_modules() {
    let marked = "impl cgp::core::component::IsTypeComponent for Key {}";
    let module = |body: &str| format!("mod own {{ pub struct Key; {body} }}");
    let names = "pub mod names { pub type Coin = super::Key; }";
    let exports = "pub use own::Key; pub use own::names;";
    for items in [
        format!("{} {exports}", module(names)),
        format!(
            "{} use own::Key as Other; pub use own::names; {marked}",
            module(names)
        )
        .replace("for Key", "for Other"),
        format!("{} pub use own::Key; {marked}", module(names)),
        format!("{} pub use own::Key; {marked}", module("")),
        format!(
            "{} pub use own::Key; {marked}",
            module("pub type Coin = Key;")
        ),
        format!(
            "{} {exports} {marked}",
            module("pub mod names { pub type Coin = u8; }")
        ),
        format!(
            "pub trait IsTypeComponent {{}} impl IsTypeComponent for Key {{}} {} {exports}",
            module(names)
        ),
    ] {
        check_module(&items, "own::Key", None);
    }
    check_module(
        &format!("{} {exports} {marked}", module(names)),
        "own::Key",
        Some(("own", "names", "Coin")),
    );
    check_module(
        "#[cgp_component(Greeter)]\n\
         pub trait CanGreet { fn greet(&self); }",
        "GreeterComponent",
        None,
    );
    check_module("", "cgp::core::types::TypeProviderComponent", None);
}

// Property: an alias of a key that is not its short name leads to no modules.
#[test]
fn another_alias_of_a_key_has_no_modules() {
    with_subject(
        "#[cgp_type] pub trait HasScalarType { type Scalar; }",
        "Subject = ScalarTypeProviderComponent",
        |cx, _, alias| assert_eq!(key_modules_by_name(cx.tcx, alias), None),
    );
}
