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
