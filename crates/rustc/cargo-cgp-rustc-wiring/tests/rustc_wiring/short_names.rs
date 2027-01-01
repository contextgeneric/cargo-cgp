//! How the wiring of a table can write the short name of a key, over the modules of a program.

use cargo_cgp_wiring::{CanPlaceShortName as _, ShortNamePlace};

use crate::rustc_wiring::support::with_subject;

/// The module of the abstract type, and that of a struct with the same name.
const KEYS: &str = "
    pub mod types {
        use cgp::prelude::*;
        #[cgp_type] pub trait HasScalarType { type Scalar; }
    }
    pub mod secret {
        mod inner { use cgp::prelude::*; #[cgp_type] pub trait HasHiddenType { type Hidden; } }
        pub use inner::HiddenTypeProviderComponent;
    }
    pub mod shapes { pub struct Scalar; }
    pub struct Any;
    pub struct Key;";

/// Check the place of the short name of `key` for the wiring of `table`, in a program with the
/// module `user` beside the keys.
fn check_place(user: &str, table: &str, key: &str, expected: ShortNamePlace) {
    let items = format!(
        "{KEYS}
        pub mod user {{ #![allow(unused_imports)] use cgp::prelude::*; {user} }}"
    );
    let alias = format!("Subject = ({table}, {key})");
    with_subject(&items, &alias, |cx, tuple, _| {
        let types = tuple.tuple_fields();
        let bound = cargo_cgp_rustc_components::bound_type(cx.tcx, types[1]);
        let short_name = bound.and_then(|bound| bound.short_name);
        assert_eq!(
            cx.short_name_place(short_name.expect("a short name"), types[0]),
            expected,
            "`{user}`"
        );
    });
}

const SCALAR: &str = "types::ScalarTypeProviderComponent";

fn in_scope(name: &str) -> ShortNamePlace {
    ShortNamePlace::InScope(name.to_owned())
}

fn import() -> ShortNamePlace {
    ShortNamePlace::Import {
        name: "Scalar".to_owned(),
        path: "crate::types::scalar_type_provider::Scalar".to_owned(),
    }
}

fn by_path() -> ShortNamePlace {
    ShortNamePlace::ByPath("crate::types::scalar_type_provider::Scalar".to_owned())
}

// Property: a short name is in scope under each name that the module has for it, needs an import
//   otherwise, and is written by its path where another type, trait, or module has its name there.
//   A function or a macro of that name takes nothing.
#[test]
fn the_module_of_the_table_decides() {
    for (user, expected) in [
        ("pub struct App;", import()),
        (
            "use crate::types::scalar_type_provider::Scalar; pub struct App;",
            in_scope("Scalar"),
        ),
        (
            "use crate::types::scalar_type_provider::Scalar as Number; pub struct App;",
            in_scope("Number"),
        ),
        (
            "use crate::types::scalar_type_provider::*; pub struct App;",
            in_scope("Scalar"),
        ),
        ("pub struct Scalar; pub struct App;", by_path()),
        ("use crate::shapes::Scalar; pub struct App;", by_path()),
        ("use crate::shapes::*; pub struct App;", by_path()),
        ("use crate::Any as Scalar; pub struct App;", by_path()),
        ("pub fn Scalar() {} pub struct App;", import()),
    ] {
        check_place(user, "user::App", SCALAR, expected);
    }
}

// Property: the table's first entry in this crate decides, and not the module of its type. A table
//   without an entry is taken at its type.
#[test]
fn the_first_entry_decides_before_the_type() {
    let wired_elsewhere = "
        pub struct App;
        pub mod wiring {
            use cgp::prelude::*;
            use crate::types::scalar_type_provider::Scalar as Number;
            delegate_components! { super::App { crate::Key: crate::Any } }
        }";
    check_place(wired_elsewhere, "user::App", SCALAR, in_scope("Number"));
}

// Property: a type parameter of the table takes its name from the module's, so the short name is
//   written by its path. One that the module has under another name keeps that name.
// Concern: a context such as `App<Scalar>` is a common form, and the bare name then means the
//   parameter, which is no key.
#[test]
fn a_parameter_of_the_table_takes_the_name() {
    let import_it = "use crate::types::scalar_type_provider::Scalar;";
    let wire_it = "delegate_components! { <Scalar> App<Scalar> { crate::Key: crate::Any } }";
    let rename_it = "use crate::types::scalar_type_provider::Scalar as Number;";
    for (context, expected) in [
        (String::new(), by_path()),
        (import_it.to_owned(), by_path()),
        (wire_it.to_owned(), by_path()),
        (rename_it.to_owned(), in_scope("Number")),
    ] {
        let user = format!("pub struct App<Scalar>(pub Scalar); {context}");
        check_place(&user, "user::App<u8>", SCALAR, expected);
    }
}

// Property: a table in the body of a function finds the short name that the body imports.
#[test]
fn the_body_of_a_function_has_names_too() {
    let in_body = "
        pub struct App;
        pub fn run() {
            use crate::types::scalar_type_provider::Scalar;
            delegate_components! { App { crate::Key: crate::Any } }
        }";
    check_place(in_body, "user::App", SCALAR, in_scope("Scalar"));
}

// Property: a short name behind a private module, and a table of another crate, have no place.
#[test]
fn a_name_or_a_table_out_of_reach_has_no_place() {
    let app = "pub struct App;";
    let hidden = "secret::HiddenTypeProviderComponent";
    check_place(app, "user::App", hidden, ShortNamePlace::OutOfReach);
    check_place(app, "String", SCALAR, ShortNamePlace::OutOfReach);
}
