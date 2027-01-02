//! The near miss of a missing key, over a program given as a list.

use cargo_cgp_facts::WiringEntry;
use cargo_cgp_wiring::CanFindSimilarWiredKey as _;

use crate::wiring::fact_cx::TestTy::{Named, Param, Path};
use crate::wiring::fact_cx::{APP, OTHER, TestFactCx, UNSPELLED, blanket_entry, entry};

/// The near miss of `target` on `App` in a program with `entries`.
fn near_miss(entries: Vec<WiringEntry<TestFactCx>>, target: &str) -> Option<String> {
    TestFactCx { entries }.similar_wired_key(APP, target)
}

// Property: a component's key and a path are each a near miss, as the entry writes them, and the
//   first of two decides.
#[test]
fn the_first_similar_component_or_path_is_the_near_miss() {
    let greeter = entry(APP, Named("GREETERComponent"));
    let shouted = entry(APP, Named("GreeterCOMPONENT"));
    let spelled = entry(APP, Named("GreeterComponent"));
    assert_eq!(
        near_miss(vec![spelled, greeter.clone(), shouted], "GreeterComponent").as_deref(),
        Some("GREETERComponent")
    );
    let path = entry(APP, Path(&[Named("app"), Named("GreeterComponent")]));
    assert_eq!(
        near_miss(vec![greeter, path], "@App.GreeterComponent").as_deref(),
        Some("@app.GreeterComponent")
    );
}

// Property: no other key counts, however close its name is: a type's, an entry for every key, one
//   without a wording, and one of another table.
#[test]
fn no_other_key_is_a_near_miss() {
    for (other, target) in [
        (entry(APP, Named("Circle")), "CIRCLE"),
        (blanket_entry(APP, Param("Key"), "ShopNs"), "SHOPNS"),
        (entry(APP, Path(&[Named("app"), UNSPELLED])), "@App.?"),
        (entry(OTHER, Named("GREETERComponent")), "GreeterComponent"),
    ] {
        assert_eq!(near_miss(vec![other], target), None, "`{target}`");
    }
}
