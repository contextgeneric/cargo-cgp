//! The statement that a table lacks for a component, over a program given as a list.
//!
//! `routing.rs` holds the choice over every combination of its facts, and these tests hold which
//! facts the program gives it.

use cargo_cgp_facts::WiringEntry;
use cargo_cgp_wiring::{CanDecideMissingRoute as _, RoutingHint};

use crate::wiring::fact_cx::TestTy::{self, Named, Param, Path, Primitive};
use crate::wiring::fact_cx::{
    APP, DEFAULT_NAMESPACE, DRAWER, LOGGER, LOOPED_TABLE, OTHER, ROUTING_NAMESPACE, TestFactCx,
    UNSPELLED, blanket_entry, entry,
};

/// A key under the path that `LoggerComponent` registers, and one under `DrawerComponent`'s own.
const REGISTERED: TestTy = Path(&[Named("app"), Named("log"), LOGGER]);
const OPENED: TestTy = Path(&[DRAWER, Named("Thin")]);

/// The statement that `App` lacks for `component` in a program with `entries`.
fn route(entries: Vec<WiringEntry<TestFactCx>>, component: TestTy) -> Option<RoutingHint> {
    TestFactCx { entries }.missing_route(APP, component)
}

/// The entry for every key of `App` that the trait `name` bounds.
fn join(name: &'static str) -> WiringEntry<TestFactCx> {
    blanket_entry(APP, Param("Key"), name)
}

/// The statement that has the namespace `namespace` inherit `DefaultNamespace`.
fn inherit(namespace: &str) -> Option<RoutingHint> {
    Some(RoutingHint::InheritNamespace {
        namespace: namespace.to_owned(),
    })
}

// Property: entries under the path that a component registers lack the join beside no entry for
//   every key, and the inheritance beside the join of a namespace that does not route the
//   component. They lack nothing beside one that does, or beside a loop over another table.
#[test]
fn entries_under_the_registered_path_lack_the_namespace() {
    let route_beside = |joined: Option<&'static str>| {
        let entries = [entry(APP, REGISTERED)].into_iter().chain(joined.map(join));
        route(entries.collect(), LOGGER)
    };
    assert_eq!(route_beside(None), Some(RoutingHint::JoinNamespace));
    assert_eq!(route_beside(Some("ShopNs")), inherit("ShopNs"));
    for joined in [ROUTING_NAMESPACE, LOOPED_TABLE] {
        assert_eq!(route_beside(Some(joined)), None, "beside `{joined}`");
    }
}

// Concern: what a join maps a component to can be unknown, as for a key that holds a type
//   parameter, and `DefaultNamespace` cannot inherit itself.
// Handled: the join of `DefaultNamespace` routes each component, whatever it maps the key to.
#[test]
fn the_default_namespace_always_routes() {
    let entries = vec![entry(APP, REGISTERED), join(DEFAULT_NAMESPACE)];
    assert_eq!(route(entries, LOGGER), None);
}

// Property: entries under a component's own key lack `open`, beside no entry for every key alone.
#[test]
fn entries_under_the_key_lack_open() {
    assert_eq!(
        route(vec![entry(APP, OPENED)], DRAWER),
        Some(RoutingHint::Open)
    );
    for joined in ["ShopNs", DEFAULT_NAMESPACE, ROUTING_NAMESPACE, LOOPED_TABLE] {
        let entries = vec![entry(APP, OPENED), join(joined)];
        assert_eq!(route(entries, DRAWER), None, "beside `{joined}`");
    }
}

// Property (assumed from the code): of several entries for every key, the last decides.
#[test]
fn the_last_entry_for_every_key_decides() {
    let entries = |first, last| vec![entry(APP, REGISTERED), join(first), join(last)];
    assert_eq!(route(entries("ShopNs", LOOPED_TABLE), LOGGER), None);
    assert_eq!(
        route(entries(LOOPED_TABLE, "ShopNs"), LOGGER),
        inherit("ShopNs")
    );
}

// Property: an entry counts only as a path of the asked table under one of the component's. A key
//   that is a component's or a type's, or has no wording, counts for nothing.
#[test]
fn other_entries_lack_no_statement() {
    for other in [
        entry(OTHER, OPENED),
        entry(APP, REGISTERED),
        entry(APP, Named("GreeterComponent")),
        entry(APP, Named("Thin")),
        entry(APP, Path(&[DRAWER, UNSPELLED])),
    ] {
        let key = other.key;
        assert_eq!(route(vec![other], DRAWER), None, "beside {key:?}");
    }
}

// Property: a key that is no struct gets no statement, even beside a path that starts with it.
#[test]
fn a_key_that_is_no_struct_gets_no_statement() {
    let byte = Primitive("u8");
    let entries = vec![entry(APP, Path(&[Primitive("u8"), Named("Thin")]))];
    assert_eq!(route(entries, byte), None);
}
