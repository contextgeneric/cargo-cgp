//! The short names of keys that a program finds by their name.

use cargo_cgp_facts::{CanFindImportPath as _, CanFindShortNames as _};

use crate::rustc_import_paths::support::with_subject;

/// Check the paths by which the root of a program with `items` imports the short names called
/// `name`.
fn check_short_names(items: &str, name: &str, expected: &[&str]) {
    with_subject(items, "Subject = ()", |cx, _, _| {
        let found = cx.short_names_called(name).into_iter();
        let short_names = found.map(|bound| bound.short_name.expect("a short name"));
        let paths: Vec<_> = short_names.map(|item| cx.import_path(item, None)).collect();
        let expected: Vec<_> = expected.iter().map(|&path| Some(path.to_owned())).collect();
        assert_eq!(paths, expected, "`{name}` with `{items}`");
    });
}

// Property: a short name of this crate comes before one of a dependency, and several of one name
//   are all found. A name that no key has is not.
#[test]
fn a_short_name_is_found_in_the_crate_and_its_dependencies() {
    let items = "pub mod types {
            use cgp::prelude::*;
            #[cgp_type] pub trait HasErrorType { type Error; }
            #[cgp_type] pub trait HasScalarType { type Scalar; }
        }";
    let of_cgp = "cgp::core::error::error_type_provider::Error";
    check_short_names("", "Error", &[of_cgp]);
    check_short_names(
        items,
        "Error",
        &["crate::types::error_type_provider::Error", of_cgp],
    );
    check_short_names(
        items,
        "Scalar",
        &["crate::types::scalar_type_provider::Scalar"],
    );
    check_short_names(items, "Scaler", &[]);
}

// Property: an item is a short name only where it is the alias that the macro wrote for a key. A
//   struct and an alias of another type in a module of the right name are none, and neither is the
//   alias of a provider trait with a name of its own.
#[test]
fn another_item_of_the_name_is_not_a_short_name() {
    for items in [
        "pub mod scalar_type_provider { pub struct Scalar; }",
        "pub mod scalar_type_provider { pub type Scalar = f64; }",
        "pub mod scalar_type_provider { pub struct Key; pub type Scalar = Key; }",
        "#[cgp_type(ProvideScalar)] pub trait HasScalar { type Scalar; }",
    ] {
        check_short_names(items, "Scalar", &[]);
    }
}
