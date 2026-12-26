//! A requirement read as a look-up in a namespace, over programs that the compiler built.

use cargo_cgp_rustc_handle::RustcFactTypes;
use cargo_cgp_rustc_testing::bound_on;
use cargo_cgp_wiring::{CanReadNamespaceLookup as _, NamespaceLookup};

use crate::rustc_wiring::support::with_subject;

// Property: a bound on the trait of a namespace gives the key that it is on and its table, without
//   the lifetimes of the table. A bound on another trait gives nothing.
#[test]
fn a_bound_on_a_namespace_is_a_look_up() {
    let items = "#[cgp_component(Greeter)]\n\
                 pub trait CanGreet { fn greet(&self); }\n\
                 pub struct Any;\n\
                 cgp_namespace! { new ShopNs { GreeterComponent: Any } }\n\
                 pub struct App<'a>(pub &'a str);\n\
                 pub trait Plain<Table> {}";
    let alias = "Subject = (GreeterComponent, App<'static>)";
    with_subject(items, alias, |cx, tuple, _| {
        let types = tuple.tuple_fields();
        let found = cx.namespace_lookup(bound_on(cx.tcx, "ShopNs", types));
        let expected = NamespaceLookup::<RustcFactTypes<'_>> {
            key: types[0],
            table: cx.tcx.erase_and_anonymize_regions(types[1]),
        };
        assert_ne!(expected.table, types[1], "the table has a lifetime");
        assert_eq!(found, Some(expected));
        assert_eq!(cx.namespace_lookup(bound_on(cx.tcx, "Plain", types)), None);
    });
}

// Property: a bound on a namespace is a look-up exactly when its key is a path or a component's.
// Concern: a bound on an ordinary type read as wiring that the table lacks, whose fix does not
//   help.
// Handled: the key decides, whatever entries the namespace has.
#[test]
fn a_look_up_is_for_a_path_or_a_component() {
    let items = "#[cgp_component(Greeter)]\n\
                 pub trait CanGreet { fn greet(&self); }\n\
                 pub struct Any;\n\
                 cgp_namespace! { new ShopNs { GreeterComponent: Any, String: Any } }\n\
                 pub struct App;";
    for (key, expected) in [
        ("GreeterComponent", true),
        ("Path!(@app.String)", true),
        ("u8", false),
        ("Vec<GreeterComponent>", false),
    ] {
        with_subject(items, &format!("Subject = ({key}, App)"), |cx, tuple, _| {
            let bound = bound_on(cx.tcx, "ShopNs", tuple.tuple_fields());
            assert_eq!(cx.namespace_lookup(bound).is_some(), expected, "`{key}`");
        });
    }
}

// Property: the bounds that look a key up are those on the trait of a wiring table and on a
//   namespace, one of the program's or one of CGP's, whatever their key is.
#[test]
fn a_bound_on_a_table_or_a_namespace_looks_a_key_up() {
    let items = "use cgp::core::component::DelegateComponent;\n\
                 cgp_namespace! { new ShopNs {} }\n\
                 pub struct App;\n\
                 pub trait Plain<Table> {}\n\
                 pub trait Agent<Table> { type Delegate; }";
    with_subject(items, "Subject = (App, u8)", |cx, tuple, _| {
        for (name, expected) in [
            ("DelegateComponent", true),
            ("ShopNs", true),
            ("DefaultNamespace", true),
            ("Plain", false),
            ("Agent", false),
        ] {
            let bound = bound_on(cx.tcx, name, tuple.tuple_fields());
            assert_eq!(cx.is_lookup(bound), expected, "`{name}`");
        }
    });
}
