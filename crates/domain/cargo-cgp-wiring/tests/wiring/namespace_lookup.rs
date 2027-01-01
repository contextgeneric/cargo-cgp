//! The cause that an unmet lookup in a namespace is, over a program given as a list.

use cargo_cgp_wiring::{CanDecideNamespaceLookup as _, MissingDispatchEntry, WiringLeaf};

use crate::wiring::fact_cx::TestTy::{self, Named, Path};
use crate::wiring::fact_cx::{APP, DRAWER, OTHER, TestBound, TestFactCx, entry};

/// The path that is looked up.
const LOOKED_UP: TestTy = Path(&[DRAWER, Named("Thin")]);

/// What can stand above a lookup, each with whether it is a lookup itself.
const PARENTS: [(Option<TestBound>, bool); 5] = [
    (None, false),
    (Some(TestBound::Ordinary), false),
    (Some(TestBound::TableLookup(LOOKED_UP, OTHER)), true),
    (Some(TestBound::TypeLookup), true),
    (Some(TestBound::Lookup(LOOKED_UP, OTHER)), true),
];

// Property: a lookup is an entry that its table lacks exactly when the table is not the context's
//   and another lookup stands above it, whether or not the context wires the key.
// Concern: a provider can bound a key by a namespace itself. The help then asked for an entry in a
//   table, which does not meet the bound, also where the entry was there.
// Handled: such a bound has the provider's requirement above it, and is left for an ordinary one.
#[test]
fn a_lookup_is_a_missing_entry_only_below_the_lookup_of_another_table() {
    let cause = MissingDispatchEntry {
        key: "PathCons<DrawerComponent, Thin>".to_owned(),
        table: "Other".to_owned(),
        abstract_type: None,
    };
    for entries in [vec![], vec![entry(APP, LOOKED_UP)]] {
        let cx = TestFactCx { entries };
        for (parent, is_lookup) in PARENTS {
            let decide =
                |table| cx.unmet_namespace_lookup(TestBound::Lookup(LOOKED_UP, table), APP, parent);
            let expected = is_lookup.then(|| WiringLeaf::MissingDispatchEntry(cause.clone()));
            assert_eq!(decide(OTHER), expected, "{parent:?}");
            assert_eq!(decide(APP), None, "{parent:?}");
        }
    }
}

// Property: a lookup of an ordinary type is an entry that a table lacks exactly when the lookup of
//   that table stands above it, and the table is not the context's. The entry is for the key of the
//   table's lookup, whatever kind it has.
// Concern: a provider can bound the type by the namespace itself, and an entry does not meet that.
// Handled: the provider's requirement stands above such a bound, and is no lookup of a table.
#[test]
fn a_type_that_a_loop_does_not_take_in_is_missing_from_its_table() {
    let cx = TestFactCx { entries: vec![] };
    let decide = |parent| cx.unmet_namespace_lookup(TestBound::TypeLookup, APP, parent);
    for (key, printed) in [
        (LOOKED_UP, "PathCons<DrawerComponent, Thin>"),
        (Named("Thin"), "Thin"),
    ] {
        let cause = MissingDispatchEntry {
            key: printed.to_owned(),
            table: "Other".to_owned(),
            abstract_type: None,
        };
        let found = decide(Some(TestBound::TableLookup(key, OTHER)));
        assert_eq!(found, Some(WiringLeaf::MissingDispatchEntry(cause)));
        assert_eq!(decide(Some(TestBound::TableLookup(key, APP))), None);
    }
    for parent in [
        None,
        Some(TestBound::Ordinary),
        Some(TestBound::TypeLookup),
        Some(TestBound::Lookup(LOOKED_UP, OTHER)),
    ] {
        assert_eq!(decide(parent), None, "{parent:?}");
    }
}

// Property: a bound on a trait that is no namespace is not a cause of this kind.
#[test]
fn an_ordinary_bound_is_no_lookup() {
    let cx = TestFactCx { entries: vec![] };
    for (parent, _) in PARENTS {
        let found = cx.unmet_namespace_lookup(TestBound::Ordinary, APP, parent);
        assert_eq!(found, None, "{parent:?}");
    }
}
