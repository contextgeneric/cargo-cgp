//! The near miss of a missing key, over tables that the compiler built.

use cargo_cgp_wiring::CanFindSimilarWiredKey as _;

use crate::rustc_wiring::support::with_subject;

/// `Keyed` has an entry for a component and one for a type, `Pathed` one for a path, and `Joined`
/// joins a namespace.
const SHOP: &str = "#[cgp_component(HTTPClient)]\n\
                    pub trait CanSend { fn send(&self); }\n\
                    pub struct Any;\n\
                    pub struct Circle;\n\
                    cgp_namespace! { new ShopNs {} }\n\
                    pub struct Keyed;\n\
                    delegate_components! { Keyed {\n\
                        HTTPClientComponent: Any,\n\
                        Circle: Any,\n\
                    } }\n\
                    pub struct Pathed;\n\
                    delegate_components! { Pathed { @app.HTTPClientComponent: Any } }\n\
                    pub struct Joined;\n\
                    delegate_components! { Joined { namespace ShopNs; } }";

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
