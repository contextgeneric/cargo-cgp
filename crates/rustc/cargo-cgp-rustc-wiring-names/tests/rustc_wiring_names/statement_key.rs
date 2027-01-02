//! The keys of `type` statements, found by their place.

use cargo_cgp_rustc_testing::last_place_of;
use cargo_cgp_wiring_names::{
    CanListNameSlots as _, CanListShortNames as _, CanListStatementKeys as _,
    CanRecognizeStatementKey as _, NameSlot, StatementKey,
};

use crate::rustc_wiring_names::support::{ReaderCx, with_names};

/// Whether each entry with the name `text` in its key, at its last place in the source, is a
/// statement whose key is that name.
fn is_statement(cx: ReaderCx<'_>, source: &str, text: &str) -> Vec<bool> {
    let span = last_place_of(cx.tcx, source, text);
    let slots = cx.name_slots_at(span).into_iter();
    let impls = slots.filter_map(|slot| match slot {
        NameSlot::<ReaderCx<'_>>::Key { impl_did, .. }
        | NameSlot::<ReaderCx<'_>>::Inside { impl_did, .. } => Some(impl_did),
        _ => None,
    });
    impls
        .map(|impl_did| cx.is_statement_key(impl_did, span))
        .collect()
}

// Property: a name that nothing declares is known as the key of its statement, plain, in a list,
//   and as the first type of a path. A later type of a path is no key, and neither is the key of a
//   `:` entry.
#[test]
fn the_key_of_a_statement_is_known_before_it_resolves() {
    let items = "use cgp::prelude::*;
        pub struct Person;
        delegate_components! { Person {
            type Plain = u8;
            type [InList, Another] = u8;
            type @app.InPath.Later = u8;
            Listed: UseType<u8>,
            @app.InEntry: UseType<u8>,
        } }";
    with_names(items, |cx, source| {
        for (text, expected) in [
            ("Plain", true),
            ("InList", true),
            ("Another", true),
            ("InPath", true),
            ("Later", false),
            ("Listed", false),
            ("InEntry", false),
        ] {
            assert_eq!(is_statement(cx, source, text), [expected], "`{text}`");
        }
    });
}

// Property: each key of an abstract type is listed with its short name, also where the module that
//   holds it has a name of its own, and one of a dependency too. A component of another kind has
//   none.
#[test]
fn every_short_name_is_listed_with_its_key() {
    let items = "use cgp::prelude::*;
        #[cgp_type] pub trait HasUnitType { type Unit; }
        #[cgp_type { provider: ProvideWeight }] pub trait HasWeightType { type Weight; }";
    with_names(items, |cx, _| {
        let path = |item| cx.tcx.def_path_str(item);
        let listed = cx.short_names().into_iter();
        let listed: Vec<(String, String)> = listed
            .map(|found| (path(found.alias), path(found.marker)))
            .collect();
        for (alias, marker) in [
            (
                "__has_unit_type::unit_type_provider::Unit",
                "__has_unit_type::UnitTypeProviderComponent",
            ),
            (
                "__has_weight_type::provide_weight::Weight",
                "__has_weight_type::ProvideWeightComponent",
            ),
        ] {
            let expected = (alias.to_owned(), marker.to_owned());
            assert!(listed.contains(&expected), "{expected:?} in {listed:?}");
        }
        let has = |name: &str| listed.iter().any(|(alias, _)| alias.ends_with(name));
        assert!(has("error_type_provider::Error"), "{listed:?}");
        assert!(
            !listed
                .iter()
                .any(|(_, key)| key.ends_with("GreeterComponent"))
        );
    });
}

/// What the statements with the key `text`, at its last place in the source, name.
fn read_keys(cx: ReaderCx<'_>, source: &str, text: &str) -> Vec<String> {
    let keys = cx.statement_keys_at(last_place_of(cx.tcx, source, text));
    let read = keys.into_iter().map(|key| match key {
        StatementKey::<ReaderCx<'_>>::Right => "right".to_owned(),
        StatementKey::<ReaderCx<'_>>::OtherType { ty, name, .. } => {
            format!("type {ty} by {name:?}")
        }
        StatementKey::<ReaderCx<'_>>::Trait { name, .. } => format!("trait {name}"),
    });
    read.collect()
}

/// Check the keys of a program with `items`, each by its text and what it names.
fn check_keys(items: &str, expected: &[(&str, &[&str])]) {
    let items = format!(
        "use cgp::prelude::*;
        #[cgp_type] pub trait HasUnitType {{ type Unit; }}
        #[cgp_type] pub trait HasCoinType<Tag> {{ type Coin; }}
        pub struct Person;
        {items}"
    );
    with_names(&items, |cx, source| {
        for (text, keys) in expected {
            assert_eq!(read_keys(cx, source, text), *keys, "`{text}`");
        }
    });
}

// Property: the key of a statement is found by its place, in a list and as the first type of a path
//   too, and is right exactly when it is the key of an abstract type: by its short name, its own
//   name, or an associated type that stands for it. A `:` entry has no such key.
#[test]
fn a_statement_has_a_right_key_or_another_type() {
    check_keys(
        "pub struct Wrong;
        pub struct InList;
        pub struct InPath;
        pub trait HasKey { type Key; }
        impl HasKey for Person { type Key = UnitTypeProviderComponent; }
        impl HasKey for u8 { type Key = u16; }
        pub type ByAlias = <Person as HasKey>::Key;
        pub type ByOther = <u8 as HasKey>::Key;
        delegate_components! { Person {
            type unit_type_provider::Unit = u8;
            type CoinTypeProviderComponent = u8;
            type [Wrong, InList] = u8;
            type @app.InPath.u32 = u8;
            type ByAlias = u8;
            type ByOther = u8;
            type (u8, u64) = u8;
            InEntry: UseType<u8>,
        } }
        pub struct InEntry;
        delegate_components! { Person { InEntry: UseType<u8> } }",
        &[
            ("unit_type_provider::Unit", &["right"]),
            ("CoinTypeProviderComponent", &["right"]),
            ("InList", &["type InList by Some(\"InList\")"]),
            ("InPath", &["type InPath by Some(\"InPath\")"]),
            ("ByAlias", &["right"]),
            ("ByOther", &["type u16 by Some(\"ByOther\")"]),
            ("(u8, u64)", &["type (u8, u64) by None"]),
            ("InEntry", &[]),
        ],
    );
}

// Property: a key keeps its parameters, in a statement and in a table that has some. A parameter in
//   the place of the key is another type.
#[test]
fn a_key_with_parameters_is_read_as_written() {
    check_keys(
        "pub struct Slot<'a, T>(pub &'a T);
        pub struct Table<T>(pub T);
        delegate_components! { Person { type <'a, T> Slot<'a, T> = Vec<T>; } }
        delegate_components! { <Key> Table<Key> { type Key = u8; } }",
        &[
            ("Slot<'a, T>", &["type Slot<'a, T> by Some(\"Slot\")"]),
            ("Key", &["type Key by Some(\"Key\")"]),
        ],
    );
}

// Property: a trait is read by the name that the program writes, whatever it was imported as. The
//   statement of a namespace has a key too.
#[test]
fn a_trait_and_a_namespace_are_read() {
    check_keys(
        "use std::error::Error as Failure;
        delegate_components! { Person { type Failure = u8; } }
        pub struct InNames;
        cgp_namespace! { new Names { type InNames = u8; } }",
        &[
            ("Failure", &["trait Failure"]),
            ("InNames", &["type InNames by Some(\"InNames\")"]),
        ],
    );
}

// Property: each statement of one macro call is listed, in the order of the program.
#[test]
fn the_statements_of_one_macro_share_a_place() {
    check_keys(
        "pub mod right { pub use crate::unit_type_provider::Unit; }
        pub mod wrong { pub struct Unit; }
        macro_rules! both { ($key:ident) => {
            pub mod first { use crate::right::$key; cgp::prelude::delegate_components! {
                super::Person { type $key = u8; }
            } }
            pub mod second { use crate::wrong::$key; cgp::prelude::delegate_components! {
                super::Person { type $key = u8; }
            } }
        } }
        both!(Unit);",
        &[("Unit", &["right", "type wrong::Unit by Some(\"Unit\")"])],
    );
}
