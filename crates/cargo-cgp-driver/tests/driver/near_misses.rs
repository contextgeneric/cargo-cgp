//! The near miss of a missing key, and its missing segment, over tables that the compiler built.

use cargo_cgp_driver::resolve::query::render_path;
use cargo_cgp_wiring::{
    CanCompareSegments as _, CanDecideMissingSegment as _, CanFindSimilarWiredKey as _, KeySegment,
    WiredSegment,
};

use crate::driver::subject::with_subject;

/// `Keyed` has an entry for a component and one for a type, `Pathed` one for a path, and `Joined`
/// joins a namespace. `Loose<u8>` and `Tight` each lack the style's segment in one key, beside
/// other keys. `Lent` has a key with a style and a shape that holds a lifetime.
const SHOP: &str = "use std::marker::PhantomData;\n\
                    #[cgp_component(HTTPClient)]\n\
                    pub trait CanSend { fn send(&self); }\n\
                    #[cgp_component(Drawer)]\n\
                    pub trait CanDraw<Style, Shape> { fn draw(&self, shape: (Style, Shape)); }\n\
                    pub struct Any;\n\
                    pub struct Thin;\n\
                    pub struct Bold;\n\
                    pub struct Circle;\n\
                    pub struct Square;\n\
                    cgp_namespace! { new ShopNs {} }\n\
                    pub struct Keyed;\n\
                    delegate_components! { Keyed {\n\
                        HTTPClientComponent: Any,\n\
                        Circle: Any,\n\
                    } }\n\
                    pub struct Pathed;\n\
                    delegate_components! { Pathed { @app.HTTPClientComponent: Any } }\n\
                    pub struct Joined;\n\
                    delegate_components! { Joined { namespace ShopNs; } }\n\
                    pub struct Loose<T>(pub PhantomData<T>);\n\
                    delegate_components! { Loose<u8> {\n\
                        open DrawerComponent;\n\
                        @DrawerComponent.Circle: Any,\n\
                        @DrawerComponent.Bold.Square: Any,\n\
                        @DrawerComponent.Thin.Square: Any,\n\
                    } }\n\
                    delegate_components! { Loose<u16> {\n\
                        open DrawerComponent;\n\
                        @DrawerComponent.<Style> Style.Circle: Any,\n\
                    } }\n\
                    pub struct Tight;\n\
                    delegate_components! { Tight {\n\
                        open DrawerComponent;\n\
                        @DrawerComponent.Circle: Any,\n\
                        @DrawerComponent.Bold.Circle: Any,\n\
                    } }\n\
                    pub type Lend<'a> = &'a str;\n\
                    pub struct Lent;\n\
                    delegate_components! { Lent {\n\
                        open DrawerComponent;\n\
                        @DrawerComponent.Bold.Lend<'static>: Any,\n\
                    } }";

/// Check the near miss of `target` among the keys of `table`.
fn check_similar(table: &str, target: &str, expected: Option<&str>) {
    with_subject(SHOP, &format!("Subject = {table}"), |cx, ty, _| {
        assert_eq!(
            cx.similar_wired_key(ty, target).as_deref(),
            expected,
            "`{target}` on `{table}`"
        );
    });
}

// Property: a component's key and a path each count as a near miss, as the entry writes them.
#[test]
fn a_component_and_a_path_can_be_a_near_miss() {
    check_similar("Keyed", "HttpClientComponent", Some("HTTPClientComponent"));
    check_similar(
        "Pathed",
        "@App.HTTPClientComponent",
        Some("@app.HTTPClientComponent"),
    );
}

// Property: a type's key and a join are never a near miss, however close their names are.
#[test]
fn a_type_and_a_join_are_no_near_miss() {
    check_similar("Keyed", "CIRCLE", None);
    check_similar("Joined", "SHOPNS", None);
}

/// Check the key that the near miss `similar` should be written as, where `missing` is the path
/// without an entry on `table`.
fn check_segment(table: &str, missing: &str, similar: &str, expected: Option<(&str, &str)>) {
    let alias = format!("Subject = ({table}, Path!({missing}))");
    with_subject(SHOP, &alias, |cx, tuple, _| {
        let types = tuple.tuple_fields();
        let expected = expected.map(|(param, key)| KeySegment {
            param: param.to_owned(),
            key: key.to_owned(),
        });
        assert_eq!(
            cx.near_miss_segment(types[0], types[1], similar),
            expected,
            "`{missing}` on `{table}`"
        );
    });
}

// Property: the missing segment is written generic where no other key gives the same shape a
//   concrete style. A key counts as none when it differs at another place or at two, or when its
//   own style is generic.
#[test]
fn a_missing_segment_is_generic_beside_keys_that_differ_elsewhere() {
    check_segment(
        "Loose<u8>",
        "@DrawerComponent.Thin.Circle",
        "@DrawerComponent.Circle",
        Some(("Style", "@DrawerComponent.<Style> Style.Circle")),
    );
}

// Property: no key is written where the table keys the same shape under another concrete style, or
//   where the near miss lacks no segment.
#[test]
fn no_key_is_written_where_it_would_overlap() {
    check_segment(
        "Tight",
        "@DrawerComponent.Thin.Circle",
        "@DrawerComponent.Circle",
        None,
    );
    check_segment(
        "Loose<u8>",
        "@DrawerComponent.Thin.Circle",
        "@DrawerComponent.Thin.Square",
        None,
    );
}

// Concern: the missing path can hold another lifetime than the key that the table writes, so the
//   two would differ at one place more.
// Handled: the lifetimes of both are erased before they compare, so the key counts as a concrete
//   style of the same shape.
#[test]
fn a_lifetime_does_not_hide_a_concrete_style() {
    let alias = "Subject<'a> = (Lent, Keyed, Path!(@DrawerComponent.Thin.Lend<'a>))";
    with_subject(SHOP, alias, |cx, tuple, _| {
        let types = tuple.tuple_fields();
        let missing = render_path(cx.tcx, types[2]).expect("the path renders");
        let similar = missing.replace("Thin.", "");
        let segment = |table| cx.near_miss_segment(table, types[2], &similar);
        assert_eq!(segment(types[0]), None, "beside the key with a style");
        assert!(segment(types[1]).is_some(), "without such a key");
    });
}

// Property: a wired segment is generic exactly when it is a type parameter itself. One that only
//   holds a parameter is another type than each that a lookup asks for.
#[test]
fn only_a_bare_parameter_is_a_generic_segment() {
    with_subject("", "Subject<T> = (T, Vec<T>, Vec<u8>)", |cx, tuple, _| {
        let [bare, held, asked] = tuple.tuple_fields()[..] else {
            panic!("the alias has three types");
        };
        assert_eq!(cx.compare_segments(bare, asked), WiredSegment::Generic);
        assert_eq!(cx.compare_segments(held, asked), WiredSegment::Other);
        assert_eq!(cx.compare_segments(asked, asked), WiredSegment::Same);
    });
}
