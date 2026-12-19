//! Tests for the anchor list's gates and acceptance, the decisions it makes before and after an
//! anchor runs: a diagnostic's shape reaches only the anchors that can read it.

use cargo_cgp_driver::resolve::{ANCHORS, AnchorInput};
use cargo_cgp_error_processing::{Causes, ChainNode, Leaf, Resolved, ResolvedClass};
use rustc_errors::ErrCode;
use rustc_errors::codes::{E0271, E0277, E0308, E0599};
use rustc_span::DUMMY_SP;

/// The position of the anchor for a call through a `#[cgp_auto_dispatch]` trait, the eighth tried.
const DISPATCH_CALL: usize = 7;

/// The position of the data-call anchor in the list, the ninth tried.
const DATA_CALL: usize = 8;

fn input(code: ErrCode, data_call_only: bool) -> AnchorInput<'static> {
    AnchorInput {
        code: Some(code),
        primary_span: DUMMY_SP,
        primary_spans: &[],
        spans: Vec::new(),
        message: None,
        data_call_only,
    }
}

/// The positions in the list whose gate lets `input` through.
fn reached(input: &AnchorInput<'_>) -> Vec<usize> {
    ANCHORS
        .iter()
        .enumerate()
        .filter(|(_, anchor)| (anchor.gate)(input))
        .map(|(position, _)| position)
        .collect()
}

// Property: a data-call-only `E0599` reaches the dispatch-call and data-call anchors alone, and a
// data-call-only `E0308` the data-call anchor alone.
#[test]
fn a_data_call_only_shape_reaches_the_data_call_anchors_alone() {
    assert_eq!(
        reached(&input(E0599, true)),
        [DISPATCH_CALL, DATA_CALL],
        "a method the probe did not find reaches the two call anchors that read it",
    );
    assert_eq!(
        reached(&input(E0308, true)),
        [DATA_CALL],
        "a mismatched argument reaches only the data-call anchor",
    );
}

// Property: an unmet obligation other than `E0277` reaches the first ten entries but the
// dispatch-call anchor, which reads only a method the probe did not find, and the last three read
// a trait used as a bound, so they stay shut.
#[test]
fn the_bound_anchors_stay_shut_for_a_projection_and_a_method_call() {
    let unmet: Vec<usize> = (0..10).filter(|&at| at != DISPATCH_CALL).collect();
    for code in [E0271, E0599] {
        assert_eq!(
            reached(&input(code, false)),
            unmet,
            "{code:?} leaves the anchors for a trait bound and the dispatch call shut",
        );
    }
}

// Property: an `E0277` reaches every entry but the dispatch-call anchor.
#[test]
fn a_trait_bound_failure_reaches_every_anchor_but_the_dispatch_call() {
    let every: Vec<usize> = (0..ANCHORS.len())
        .filter(|&at| at != DISPATCH_CALL)
        .collect();
    assert_eq!(
        reached(&input(E0277, false)),
        every,
        "E0277 opens every gate but the dispatch call's"
    );
}

fn resolved_with(leaf: Leaf) -> Resolved {
    Resolved {
        context: "Person".to_owned(),
        consumers: vec!["BuildField".to_owned()],
        class: ResolvedClass::DataOperation,
        subject_is_context: false,
        causes: Causes::from_sub_chains([(leaf.clone(), vec![ChainNode::Leaf(leaf)])]),
    }
}

fn data_state() -> Leaf {
    Leaf::FieldAlreadySet {
        name: "name".to_owned(),
        owner: "Person".to_owned(),
    }
}

fn plain_bound() -> Leaf {
    Leaf::Bound {
        summary: "u8: Clone".to_owned(),
    }
}

// Property: an `E0308` is explained only by a field or variant state; every other shape the anchor
// reads is explained by whatever it resolved.
// Concern: a mismatched argument is usually a plain type error, which a resolution must not
// replace.
// Handled: the entry's `accept` reads each cause's leaf.
#[test]
fn the_data_call_anchor_accepts_a_mismatch_only_for_a_data_state() {
    let accept = ANCHORS[DATA_CALL].accept;
    assert!(
        accept(&input(E0308, true), &resolved_with(data_state())),
        "a data state explains a mismatched argument",
    );
    assert!(
        !accept(&input(E0308, true), &resolved_with(plain_bound())),
        "a plain bound does not explain a mismatched argument",
    );
    assert!(
        accept(&input(E0599, true), &resolved_with(plain_bound())),
        "any cause explains a method the probe did not find",
    );
    assert!(
        accept(&input(E0277, false), &resolved_with(plain_bound())),
        "any cause explains an unmet bound",
    );
}
