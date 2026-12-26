//! Tests for the choice of the registration that a caret is about, over a program given as a list.
//!
//! The fixtures under `tests/ui/wiring/orphan-rule/` pin the facts that the compiler gives.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_wiring_conflicts::{
    ClassifyOrphanConflict as _, OrphanCandidate, OrphanConflict, OrphanTrigger,
};
use cargo_cgp_wiring_key::WiringKey;

use crate::wiring_conflicts::fact_cx::{
    BLANKET_KEY, REOPENING_IMPL, TestFactCx, TestSpan, UNWORDED_KEY, bytes, registration,
};

/// The decision on a caret at `range` in a program with `candidates`.
fn classify(
    candidates: Vec<OrphanCandidate<TestFactCx>>,
    range: ByteRange,
    from_cgp_macro: bool,
) -> Option<OrphanConflict> {
    let cx = TestFactCx {
        candidates,
        ..TestFactCx::default()
    };
    cx.classify_orphan_conflict(TestSpan {
        range,
        from_cgp_macro,
        call: 0,
    })
}

/// The key of the decided registration, by its name.
fn decided_key(conflict: Option<OrphanConflict>) -> Option<String> {
    conflict.map(|conflict| match conflict.key {
        WiringKey::Component(name) => name,
        key => panic!("the test's keys are components, not {key:?}"),
    })
}

/// Two registrations with a gap between them, at bytes 10 to 20 and 30 to 40.
fn two() -> Vec<OrphanCandidate<TestFactCx>> {
    vec![
        registration("Greeter", bytes(10, 20)),
        registration("Announcer", bytes(30, 40)),
    ]
}

// Property: a caret that overlaps or touches the impl of a registration decides for that one,
//   whichever place it has in the list, and whether or not a macro generated the caret.
#[test]
fn a_caret_on_a_registration_decides_for_it() {
    for from_cgp_macro in [false, true] {
        for (range, key) in [
            (bytes(10, 20), "Greeter"),
            (bytes(12, 14), "Greeter"),
            (bytes(5, 10), "Greeter"),
            (bytes(20, 25), "Greeter"),
            (bytes(30, 40), "Announcer"),
            (bytes(39, 50), "Announcer"),
        ] {
            let decided = decided_key(classify(two(), range, from_cgp_macro));
            assert_eq!(decided.as_deref(), Some(key), "a caret at {range:?}");
        }
    }
}

// Property: of several registrations at the caret, the one of the caret's macro call is reported,
//   in every order, and the first where none is of that call.
// Concern: the calls of one macro write their impls at one place.
// Handled: the call that wrote each impl is compared with that of the caret.
#[test]
fn a_caret_decides_for_the_registration_of_its_macro_call() {
    let range = bytes(10, 20);
    let of_call = |impl_did, key| OrphanCandidate::<TestFactCx> {
        impl_did,
        ..registration(key, range)
    };
    let greeter = of_call("one", "Greeter");
    let announcer = of_call("two", "Announcer");
    for candidates in [[greeter.clone(), announcer.clone()], [announcer, greeter]] {
        let first = candidates[0].key;
        let cx = TestFactCx {
            candidates: candidates.to_vec(),
            calls: vec![("one", 1), ("two", 2)],
        };
        for (call, key) in [(1, "Greeter"), (2, "Announcer"), (3, first)] {
            let caret = TestSpan {
                range,
                from_cgp_macro: false,
                call,
            };
            let decided = decided_key(cx.classify_orphan_conflict(caret));
            assert_eq!(decided.as_deref(), Some(key), "a caret of the call {call}");
        }
    }
}

// Property: a caret on no registration decides only for the single one of the program, and only
//   when a CGP macro generated the caret.
#[test]
fn a_caret_beside_the_registrations_needs_one_candidate_and_a_cgp_macro() {
    let beside = bytes(50, 60);
    for from_cgp_macro in [false, true] {
        for count in 0..=2 {
            let candidates = two().into_iter().take(count).collect();
            let decided = decided_key(classify(candidates, beside, from_cgp_macro));
            let expected = (count == 1 && from_cgp_macro).then_some("Greeter");
            assert_eq!(
                decided.as_deref(),
                expected,
                "{count} candidates, a caret of a CGP macro: {from_cgp_macro}"
            );
        }
    }
}

// Property: a registration whose key has no wording, or is a blanket one, is not reported.
// Concern: declining the key could fall through to another registration.
// Handled: the caret has chosen by then, so the other one, which is first here, is not asked.
#[test]
fn a_key_that_cannot_be_reported_declines() {
    let range = bytes(30, 40);
    for key in [UNWORDED_KEY, BLANKET_KEY] {
        let candidates = vec![
            registration("Greeter", bytes(10, 20)),
            registration(key, range),
        ];
        assert_eq!(classify(candidates, range, true), None, "the key `{key}`");
    }
}

// Property: the report names the namespace, the key, and the construct of the registration that the
//   caret chose.
#[test]
fn the_report_describes_the_chosen_registration() {
    let range = bytes(30, 40);
    let reopened = OrphanCandidate::<TestFactCx> {
        impl_did: REOPENING_IMPL,
        trait_did: "OtherNamespace",
        ..registration("Announcer", range)
    };
    let candidates = vec![registration("Greeter", bytes(10, 20)), reopened];
    assert_eq!(
        classify(candidates, range, false),
        Some(OrphanConflict {
            namespace: "OtherNamespace".to_owned(),
            key: WiringKey::Component("Announcer".to_owned()),
            trigger: OrphanTrigger::Reopen,
        })
    );
}
