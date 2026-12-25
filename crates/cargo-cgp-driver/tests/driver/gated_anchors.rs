//! Tests for the type-level list of anchors that finds the failure behind a diagnostic.
//!
//! The list decides by gates and by order, so the tests run a list of anchors of their own, over a
//! diagnostic whose message says what each of them makes of it. The order and the gates of the
//! shipped anchors are held by `anchors.rs`.

use std::cell::RefCell;

use cargo_cgp_cause::Causes;
use cargo_cgp_driver::resolve::{
    AnchorInput, AnchorKind, AnchorResolver, AnchorResolverComponent, AnchorRule, FailureResolver,
    GatedAnchors, HasAnchorRule,
};
use cargo_cgp_leaf::{ConsumerFailure, RealLeaf, Resolved, ResolvedClass};
use cgp::prelude::*;
use rustc_span::DUMMY_SP;

/// What an anchor makes of a diagnostic, as the character of the message at its number.
const SHUT: u8 = b'-';
const DECLINES: u8 = b'd';
const RESOLVES: u8 = b'r';

/// A context that records the numbers of the anchors that were asked.
#[derive(Default, HasField)]
struct Recorder {
    asked: RefCell<Vec<usize>>,
}

/// The anchor with a number. The odd ones read a call.
struct Numbered<const N: usize>;

/// What the anchor with the number `N` makes of `input`.
fn answer<const N: usize>(input: &AnchorInput<'_>) -> u8 {
    input
        .message
        .expect("the message has the answers")
        .as_bytes()[N]
}

impl<const N: usize> HasAnchorRule for Numbered<N> {
    const RULE: AnchorRule = AnchorRule {
        kind: AnchorKind::CheckEntry,
        gate: |input| answer::<N>(input) != SHUT,
        at_call: N % 2 == 1,
    };
}

#[cgp_impl(Numbered<N>)]
impl<const N: usize> AnchorResolver {
    fn resolve_anchor(
        &self,
        #[implicit] asked: &RefCell<Vec<usize>>,
        input: &AnchorInput<'_>,
    ) -> Option<Resolved> {
        asked.borrow_mut().push(N);
        (answer::<N>(input) == RESOLVES).then(|| Resolved {
            context: N.to_string(),
            consumers: Vec::new(),
            class: ResolvedClass::Consumer(ConsumerFailure),
            subject_is_context: true,
            causes: Causes::<RealLeaf>::default(),
        })
    }
}

type Three = GatedAnchors<Product![Numbered<0>, Numbered<1>, Numbered<2>]>;

// Property: `GatedAnchors`'s, over every answer of each anchor in a list of three.
#[test]
fn the_first_open_anchor_that_resolves_decides_and_ends_the_list() {
    let answers = [SHUT, DECLINES, RESOLVES];
    // Each number names one answer of each anchor, by its digits in base three.
    for number in 0..27 {
        let given = [number / 9, number / 3 % 3, number % 3].map(|digit| answers[digit]);
        let message = String::from_utf8(given.to_vec()).expect("the answers are ASCII");
        let decides = given.iter().position(|&answer| answer == RESOLVES);
        let asked: Vec<usize> = (0..=decides.unwrap_or(2))
            .filter(|&at| given[at] != SHUT)
            .collect();

        let cx = Recorder::default();
        let found = Three::resolve_failure(
            &cx,
            &AnchorInput {
                code: None,
                primary_span: DUMMY_SP,
                primary_spans: &[],
                spans: Vec::new(),
                message: Some(&message),
                data_call_only: false,
            },
        );
        assert_eq!(
            found.map(|(resolved, at_call)| (resolved.context, at_call)),
            decides.map(|at| (at.to_string(), at % 2 == 1)),
            "the failure for {message}",
        );
        assert_eq!(
            cx.asked.into_inner(),
            asked,
            "the anchors asked for {message}"
        );
    }
}
