//! The cause that an unmet lookup in a namespace is, over a program given as a list.

use cargo_cgp_wiring::{
    CanDecideNamespaceLookup as _, MissingDispatchEntry, MissingRedirectWiring,
    MissingRedirectWiringFix, NilPayloadFix, WiringLeaf,
};

use crate::wiring::fact_cx::TestTy::{self, Named, Path};
use crate::wiring::fact_cx::{APP, DRAWER, NIL, OTHER, TestBound, TestFactCx, entry};

/// The path that is looked up, and a program where `App` has a near miss of it.
const LOOKED_UP: TestTy = Path(&[DRAWER, Named("Thin"), NIL]);

fn cx() -> TestFactCx {
    let entries = vec![entry(APP, Path(&[DRAWER, NIL]))];
    TestFactCx { entries }
}

// Property: a lookup for the context's own table is a path that the context does not wire, with its
//   near miss and whether it ends in `Nil`.
// Property (assumed from the code): it has no generic key in the near miss's place, also where the
//   near miss lacks a parameter's segment.
#[test]
fn a_lookup_for_the_context_is_a_path_that_it_does_not_wire() {
    let cause = MissingRedirectWiring {
        path: "PathCons<DrawerComponent, Thin, Nil>".to_owned(),
        context: "App".to_owned(),
        fix: MissingRedirectWiringFix {
            similar: Some("@DrawerComponent.Nil".to_owned()),
            segment: None,
            nil_payload: NilPayloadFix {
                nil_key: true,
                variant: None,
            },
        },
    };
    assert_eq!(
        cx().unmet_namespace_lookup(TestBound::Lookup(LOOKED_UP, APP), APP),
        Some(WiringLeaf::MissingRedirectWiring(cause))
    );
}

// Property: a lookup for another table is an entry that this table lacks.
#[test]
fn a_lookup_for_another_table_is_an_entry_that_it_lacks() {
    let cause = MissingDispatchEntry {
        key: "PathCons<DrawerComponent, Thin, Nil>".to_owned(),
        table: "Other".to_owned(),
    };
    assert_eq!(
        cx().unmet_namespace_lookup(TestBound::Lookup(LOOKED_UP, OTHER), APP),
        Some(WiringLeaf::MissingDispatchEntry(cause))
    );
}

// Property: a bound on a trait that is no namespace is not a cause of this kind.
#[test]
fn an_ordinary_bound_is_no_lookup() {
    assert_eq!(cx().unmet_namespace_lookup(TestBound::Ordinary, APP), None);
}
