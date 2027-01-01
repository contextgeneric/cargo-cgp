//! The module that `#[cgp_type]` writes for a key, over keys of a program and of `cgp`.

use cargo_cgp_rustc_components::key_module;

use crate::rustc_components::support::with_subject;

/// Check the module and the short name of the struct `key` in a program with `items`, each as the
/// last name of its path.
fn check_module(items: &str, key: &str, expected: Option<(&str, &str)>) {
    with_subject(items, &format!("Subject = {key}"), |cx, ty, _| {
        let key_did = ty.ty_adt_def().expect("the key is a struct").did();
        let found = key_module(cx.tcx, key_did);
        let names = found.map(|own| {
            let name = |item| cx.tcx.item_name(item).to_string();
            (name(own.module), name(own.short_name))
        });
        let expected = expected.map(|(module, name)| (module.to_owned(), name.to_owned()));
        assert_eq!(names, expected, "the module of `{key}` with `{items}`");
    });
}

// Property: a key that `#[cgp_type]` declares has its module and its short name, in this crate and
//   in another, whatever arguments the key has and whatever the provider trait is called.
#[test]
fn the_key_of_an_abstract_type_has_its_module() {
    check_module(
        "#[cgp_type]\n\
         pub trait HasScalarType { type Scalar; }",
        "ScalarTypeProviderComponent",
        Some(("scalar_type_provider", "Scalar")),
    );
    check_module(
        "#[cgp_type]\n\
         pub trait HasValueType<Tag> { type Value; }\n\
         #[cgp_type(ProvideCoin)]\n\
         pub trait HasCoin { type Coin; }",
        "ProvideCoinComponent",
        Some(("provide_coin", "Coin")),
    );
    check_module(
        "#[cgp_type { name: PriceKey<Tag>, provider: PriceTypeProvider }]\n\
         pub trait HasPriceType<Tag> { type Price; }",
        "PriceKey<u8>",
        Some(("price_type_provider", "Price")),
    );
    check_module(
        "",
        "cgp::core::error::ErrorTypeProviderComponent",
        Some(("error_type_provider", "Error")),
    );
}

// Property: each of the three facts is needed: the marker, the alias of the key itself, and the
//   re-export around the module. A component that is no abstract type, and the key of `HasType`,
//   stand beside their traits.
// Concern: a program's own trait can be called `IsTypeComponent`.
// Handled: the marker is the trait that `cgp` defines.
#[test]
fn another_struct_has_no_module() {
    let marked = "impl cgp::core::component::IsTypeComponent for own::Key {}";
    let module = |body: &str| format!("pub mod own {{ pub struct Key; {body} }}");
    let alias = "pub type Coin = Key;";
    for items in [
        format!("{} pub use own::Key;", module(alias)),
        format!("{} {marked}", module(alias)),
        format!("{} pub use own::Key as Other; {marked}", module(alias)),
        format!("{} pub use own::Key; {marked}", module("")),
        format!(
            "{} pub use own::Key; {marked}",
            module("pub type Coin = u8;")
        ),
        format!(
            "pub trait IsTypeComponent {{}} impl IsTypeComponent for own::Key {{}} {} pub use \
             own::Key;",
            module(alias)
        ),
    ] {
        check_module(&items, "own::Key", None);
    }
    check_module(
        &format!("{} pub use own::Key; {marked}", module(alias)),
        "own::Key",
        Some(("own", "Coin")),
    );
    check_module(
        "#[cgp_component(Greeter)]\n\
         pub trait CanGreet { fn greet(&self); }",
        "GreeterComponent",
        None,
    );
    check_module("", "cgp::core::types::TypeProviderComponent", None);
}
