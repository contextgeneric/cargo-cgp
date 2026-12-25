//! Tests for the rules of the shipped anchors, read off their list without a context: the order,
//! the gates, by which a diagnostic's shape reaches only the anchors that can read it, and the
//! anchors that read a call. The last test holds what the data-call anchor accepts of its own
//! resolution.

use cargo_cgp_bounds::Bound;
use cargo_cgp_cause::{CanMergeCauses as _, ChainNode};
use cargo_cgp_data::{FieldAlreadySet, StepsFix};
use cargo_cgp_driver::resolve::Anchors;
use cargo_cgp_driver::resolve::call_site::AcceptDataCall as _;
use cargo_cgp_leaf::{DataOperationFailure, Leaf, RealLeaf, Resolved, ResolvedClass};
use cargo_cgp_rustc_anchors::{AnchorInput, AnchorKind, HasAnchorRules as _};
use rustc_errors::ErrCode;
use rustc_errors::codes::{E0271, E0277, E0308, E0599};
use rustc_span::DUMMY_SP;

use crate::driver::leaf_cx::LeafCx;

/// The position of `kind`'s entry in the list.
fn position(kind: AnchorKind) -> usize {
    Anchors::rules()
        .iter()
        .position(|rule| rule.kind == kind)
        .unwrap_or_else(|| panic!("the list holds an entry for {kind:?}"))
}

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
    Anchors::rules()
        .iter()
        .enumerate()
        .filter(|(_, rule)| (rule.gate)(input))
        .map(|(position, _)| position)
        .collect()
}

// Property: the anchors are tried in the order that `typed-resolution/anchors.md` gives in the
// knowledge base.
// Concern: the first anchor that succeeds decides the failure, so two anchors that both read a
// diagnostic give another cause or chain when they change places.
#[test]
fn the_anchors_are_tried_in_their_documented_order() {
    let kinds: Vec<AnchorKind> = Anchors::rules().iter().map(|rule| rule.kind).collect();
    assert_eq!(
        kinds,
        [
            AnchorKind::CheckEntry,
            AnchorKind::ProviderCheck,
            AnchorKind::ImplSite,
            AnchorKind::WrapperChain,
            AnchorKind::CallSite,
            AnchorKind::UseSite,
            AnchorKind::UseSiteConsumer,
            AnchorKind::DispatchCall,
            AnchorKind::DataCall,
            AnchorKind::ProviderCall,
            AnchorKind::BoundCall,
            AnchorKind::UseSiteBlanketTrait,
            AnchorKind::ForwardingEntry,
        ],
    );
}

// Property: `at_call` is set exactly on the anchors that read a call expression, and on the one
// that reads a wiring entry, which fails as the consumer it wires.
#[test]
fn the_anchors_at_a_call_plan_a_use_site_failure() {
    let at_call: Vec<AnchorKind> = Anchors::rules()
        .iter()
        .filter(|rule| rule.at_call)
        .map(|rule| rule.kind)
        .collect();
    assert_eq!(
        at_call,
        [
            AnchorKind::CallSite,
            AnchorKind::DispatchCall,
            AnchorKind::DataCall,
            AnchorKind::ProviderCall,
            AnchorKind::BoundCall,
            AnchorKind::ForwardingEntry,
        ],
    );
}

// Property: the call-site anchor runs before the use-site anchors by component and by consumer,
// which take the context from the diagnostic's spans and guess the obligation.
// Concern: a by-component re-check can name an entry that fails on its own. The call does not need
// that entry, and the call-site anchor reads the cause that the call does need.
// Handled: the list places the call-site entry ahead of both use-site entries.
#[test]
fn the_call_site_anchor_runs_before_the_span_reading_use_site_anchors() {
    let call_site = position(AnchorKind::CallSite);
    for use_site in [AnchorKind::UseSite, AnchorKind::UseSiteConsumer] {
        assert!(
            call_site < position(use_site),
            "the call-site anchor runs before {use_site:?}",
        );
    }
}

// Property: a data-call-only `E0599` reaches the dispatch-call and data-call anchors alone, and a
// data-call-only `E0308` the data-call anchor alone.
#[test]
fn a_data_call_only_shape_reaches_the_data_call_anchors_alone() {
    let (dispatch_call, data_call) = (
        position(AnchorKind::DispatchCall),
        position(AnchorKind::DataCall),
    );
    assert_eq!(
        reached(&input(E0599, true)),
        [dispatch_call, data_call],
        "a method the probe did not find reaches the two call anchors that read it",
    );
    assert_eq!(
        reached(&input(E0308, true)),
        [data_call],
        "a mismatched argument reaches only the data-call anchor",
    );
}

/// The positions of every entry but those of `shut`.
fn every_but(shut: &[AnchorKind]) -> Vec<usize> {
    let kinds: Vec<AnchorKind> = Anchors::rules().iter().map(|rule| rule.kind).collect();
    (0..kinds.len())
        .filter(|&at| !shut.contains(&kinds[at]))
        .collect()
}

// Property: a method call (`E0599`) reaches every entry but four: the dispatch-call anchor, which
// reads only a method the probe did not find, and the three anchors that read a bound.
#[test]
fn the_bound_anchors_stay_shut_for_a_method_call() {
    assert_eq!(
        reached(&input(E0599, false)),
        every_but(&[
            AnchorKind::DispatchCall,
            AnchorKind::BoundCall,
            AnchorKind::UseSiteBlanketTrait,
            AnchorKind::ForwardingEntry,
        ]),
        "a method call leaves the anchors for a bound and the dispatch call shut",
    );
}

// Property: a projection mismatch (`E0271`) reaches every entry but the dispatch-call anchor and
// the two anchors that read a trait used as a bound. The bound-call anchor is among those it
// reaches, since a generic function's bound can fail on an associated type.
#[test]
fn a_projection_mismatch_reaches_the_bound_call_anchor() {
    assert_eq!(
        reached(&input(E0271, false)),
        every_but(&[
            AnchorKind::DispatchCall,
            AnchorKind::UseSiteBlanketTrait,
            AnchorKind::ForwardingEntry,
        ]),
        "E0271 opens the bound-call anchor's gate, and not the two trait-bound gates",
    );
}

// Property: an `E0277` reaches every entry but the dispatch-call anchor.
#[test]
fn a_trait_bound_failure_reaches_every_anchor_but_the_dispatch_call() {
    let every: Vec<usize> = (0..Anchors::rules().len())
        .filter(|&at| at != position(AnchorKind::DispatchCall))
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
        class: ResolvedClass::DataOperation(DataOperationFailure),
        subject_is_context: false,
        causes: LeafCx.from_sub_chains([(leaf.clone(), vec![ChainNode::<RealLeaf>::Leaf(leaf)])]),
    }
}

fn data_state() -> Leaf {
    Leaf::FieldAlreadySet(FieldAlreadySet {
        name: "name".to_owned(),
        owner: "Person".to_owned(),
        steps: StepsFix::default(),
    })
}

fn plain_bound() -> Leaf {
    Leaf::Bound(Bound {
        summary: "u8: Clone".to_owned(),
        fix: None,
    })
}

// Property: an `E0308` is explained only by a field or variant state; every other shape the anchor
// reads is explained by whatever it resolved.
// Concern: a mismatched argument is usually a plain type error, which a resolution must not
// replace.
// Handled: the anchor keeps only what `accept_data_call` accepts, which reads each cause's leaf, as
// `tests/ui/data/extensible-data/build_field_misspelled_last_field.rs` pins.
#[test]
fn the_data_call_anchor_accepts_a_mismatch_only_for_a_data_state() {
    let accept =
        |input: &AnchorInput<'_>, resolved: &Resolved| LeafCx.accept_data_call(input, resolved);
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
