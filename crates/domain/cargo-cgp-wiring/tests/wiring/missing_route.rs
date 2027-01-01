//! The statement that a table lacks for a component, over a program given as a list.
//!
//! `routing.rs` holds the choice over every combination of its facts, and these tests hold which
//! facts the program gives it.

use cargo_cgp_facts::WiringEntry;
use cargo_cgp_wiring::{CanDecideMissingRoute as _, RoutingHint};

use crate::wiring::fact_cx::TestTy::{self, Named, Param, Path, Primitive};
use crate::wiring::fact_cx::{
    APP, DEFAULT_NAMESPACE, DRAWER, FILTER, GREETER, LOGGER, LOOPED_TABLE, OTHER, TestFactCx,
    UNSPELLED, VALUE, blanket_entry, entry,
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

// Property: entries under the path that a component registers need the join where the table has no
//   other entry. Beside an entry for every key, they get no statement. A context can join only one
//   namespace, so beside a join no statement of the context reaches the entries.
#[test]
fn entries_under_the_registered_path_lack_the_namespace() {
    let route_beside = |joined: Option<&'static str>| {
        let entries = [entry(APP, REGISTERED)].into_iter().chain(joined.map(join));
        route(entries.collect(), LOGGER)
    };
    assert_eq!(route_beside(None), Some(RoutingHint::JoinNamespace));
    for joined in ["ShopNs", DEFAULT_NAMESPACE, LOOPED_TABLE] {
        assert_eq!(route_beside(Some(joined)), None, "beside `{joined}`");
    }
}

// Property: an entry by the key of a component that `DefaultNamespace` has an entry for takes the
//   join away from the entries under another component's path. An entry by any other key leaves the
//   join in place.
// Concern: the namespace has an entry for each component that registers a path or has a default
//   provider there. The join would conflict with an entry of the context for the same key.
#[test]
fn a_key_of_the_namespace_leaves_out_the_join() {
    let route_beside = |key| route(vec![entry(APP, REGISTERED), entry(APP, key)], LOGGER);
    for registered in [FILTER, GREETER] {
        assert_eq!(route_beside(registered), None, "beside {registered:?}");
    }
    let opened = vec![
        entry(APP, REGISTERED),
        entry(APP, FILTER),
        entry(APP, Path(&[LOGGER, Named("Thin")])),
    ];
    assert_eq!(route(opened, LOGGER), Some(RoutingHint::Open));
    for key in [DRAWER, Named("Thin"), Path(&[FILTER, Named("Thin")])] {
        let join = Some(RoutingHint::JoinNamespace);
        assert_eq!(route_beside(key), join, "beside {key:?}");
    }
}

// Property: entries under a component's own key lack `open`, beside no entry for every key alone.
#[test]
fn entries_under_the_key_lack_open() {
    assert_eq!(
        route(vec![entry(APP, OPENED)], DRAWER),
        Some(RoutingHint::Open)
    );
    for joined in ["ShopNs", DEFAULT_NAMESPACE, LOOPED_TABLE] {
        let entries = vec![entry(APP, OPENED), join(joined)];
        assert_eq!(route(entries, DRAWER), None, "beside `{joined}`");
    }
}

// Property: the component lacks a statement only for a path of the asked table under one of its
//   own. An entry of another table, one under another component's path, one by a component's or a
//   type's key, and one without a wording give none.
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

// Property: an entry counts for `open` exactly when its path starts with the component's key,
//   compared as a type. So the key may print with its path or with arguments. An entry under
//   another component with the same name does not count, and neither does one whose key has other
//   arguments.
// Concern: after a glob import, the compiler prints a key with its path, which differs from the
//   name of the component.
#[test]
fn an_entry_under_the_key_is_found_by_its_type() {
    const FOREIGN: TestTy = Named("shop::DrawerComponent");
    const OTHER_TAG: TestTy = Named("shop::ValueTypeProviderComponent<AgeTag>");
    let entry_under = |key| match key {
        FOREIGN => entry(APP, Path(&[FOREIGN, Named("Thin")])),
        VALUE => entry(APP, Path(&[VALUE, Named("Thin")])),
        _ => entry(APP, OPENED),
    };
    for key in [DRAWER, FOREIGN, VALUE] {
        for component in [DRAWER, FOREIGN, VALUE, OTHER_TAG] {
            let expected = (key == component).then_some(RoutingHint::Open);
            let found = route(vec![entry_under(key)], component);
            assert_eq!(found, expected, "an entry under {key:?} for {component:?}");
        }
    }
}

// Property: a key that is no struct gets no statement, even beside a path that starts with it.
#[test]
fn a_key_that_is_no_struct_gets_no_statement() {
    let byte = Primitive("u8");
    let entries = vec![entry(APP, Path(&[Primitive("u8"), Named("Thin")]))];
    assert_eq!(route(entries, byte), None);
}
