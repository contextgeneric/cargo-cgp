//! The cause that a missing entry is, with what its `help`s state, over a program given as a list.

use cargo_cgp_wiring::{
    CanNameMissingComponent as _, CanNameMissingEntry as _, CanNameMissingPath as _,
    MissingDispatchEntry, MissingRedirectWiring, MissingRedirectWiringFix, MissingWiring,
    MissingWiringFix, NilPayloadFix, RoutingHint,
};

use crate::wiring::fact_cx::TestTy::{self, Named, Path, Primitive};
use crate::wiring::fact_cx::{APP, DRAWER, NIL, OTHER, TestFactCx, UNSPELLED, entry};

const THIN: TestTy = Named("Thin");
const CIRCLE: TestTy = Named("Circle");

// Property: a missing component has the near miss of its name, and the statement that would route
//   it.
#[test]
fn a_missing_component_has_its_near_miss_and_its_route() {
    let entries = vec![
        entry(APP, Named("DRAWERComponent")),
        entry(APP, Path(&[DRAWER, THIN])),
    ];
    let cause = MissingWiring {
        component: "DrawerComponent".to_owned(),
        owner: "App".to_owned(),
        abstract_type: None,
        fix: MissingWiringFix {
            similar: Some("DRAWERComponent".to_owned()),
            routing: Some(RoutingHint::Open),
            statement: None,
        },
    };
    let cx = TestFactCx { entries };
    assert_eq!(cx.missing_component(APP, DRAWER), cause);
}

// Property: a missing component is named as it prints, with its module where it has one, and its
//   near miss is that of its own name.
#[test]
fn a_missing_component_is_named_with_its_module() {
    let cause = MissingWiring {
        component: "shop::DrawerComponent".to_owned(),
        owner: "App".to_owned(),
        abstract_type: None,
        fix: MissingWiringFix {
            similar: Some("DRAWERComponent".to_owned()),
            routing: None,
            statement: None,
        },
    };
    let cx = TestFactCx {
        entries: vec![entry(APP, Named("DRAWERComponent"))],
    };
    assert_eq!(
        cx.missing_component(APP, Named("shop::DrawerComponent")),
        cause
    );
}

// Property: a key that is no struct reads as it prints.
#[test]
fn a_key_that_is_no_struct_reads_as_it_prints() {
    let cause = MissingWiring {
        component: "u8".to_owned(),
        owner: "App".to_owned(),
        abstract_type: None,
        fix: MissingWiringFix::default(),
    };
    let cx = TestFactCx { entries: vec![] };
    assert_eq!(cx.missing_component(APP, Primitive("u8")), cause);
}

/// The cause that `App` does not wire a path that prints as `path`, with `fix`.
fn unwired(path: &str, fix: MissingRedirectWiringFix) -> MissingRedirectWiring {
    MissingRedirectWiring {
        path: path.to_owned(),
        context: "App".to_owned(),
        abstract_type: None,
        fix,
    }
}

// Property: a missing path has its near miss, also where the two differ in a whole segment.
#[test]
fn a_missing_path_has_its_near_miss() {
    let entries = vec![entry(APP, Path(&[DRAWER, CIRCLE]))];
    let cx = TestFactCx { entries };
    let fix = MissingRedirectWiringFix {
        similar: Some("@DrawerComponent.Circle".to_owned()),
        nil_payload: NilPayloadFix::default(),
        statement: None,
    };
    assert_eq!(
        cx.missing_path(APP, Path(&[DRAWER, THIN, CIRCLE])),
        unwired("PathCons<DrawerComponent, Thin, Circle>", fix)
    );
}

// Property: a path without a spelling has no near miss, and is still named as it prints.
#[test]
fn a_path_without_a_spelling_has_no_near_miss() {
    let entries = vec![entry(APP, Path(&[Named("app"), CIRCLE]))];
    let cx = TestFactCx { entries };
    assert_eq!(
        cx.missing_path(APP, Path(&[UNSPELLED, CIRCLE])),
        unwired("PathCons<?, Circle>", MissingRedirectWiringFix::default())
    );
}

// Property: a path tells whether its last segment is `Nil`, and names no variant. A `Nil` before
//   the last segment does not count.
#[test]
fn only_a_last_segment_can_be_the_payload_of_a_fieldless_variant() {
    let cx = TestFactCx { entries: vec![] };
    for (segments, nil_key) in [
        (&[DRAWER, NIL] as &'static [TestTy], true),
        (&[NIL, DRAWER], false),
        (&[DRAWER, CIRCLE], false),
    ] {
        let fix = cx.missing_path(APP, Path(segments)).fix;
        let expected = NilPayloadFix {
            nil_key,
            variant: None,
        };
        assert_eq!(fix.nil_payload, expected, "{segments:?}");
    }
}

// Property: an entry that a provider's table lacks is named in full, whatever kind its key is.
#[test]
fn a_missing_entry_is_named_in_full() {
    let cx = TestFactCx { entries: vec![] };
    for (key, printed) in [
        (DRAWER, "DrawerComponent"),
        (Primitive("u8"), "u8"),
        (Path(&[DRAWER, CIRCLE]), "PathCons<DrawerComponent, Circle>"),
    ] {
        let cause = MissingDispatchEntry {
            key: printed.to_owned(),
            table: "Other".to_owned(),
            abstract_type: None,
        };
        assert_eq!(cx.missing_entry(OTHER, key), cause);
    }
}
