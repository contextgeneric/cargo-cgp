//! What the data-call anchor accepts of its own resolution.

use cargo_cgp_bounds::Bound;
use cargo_cgp_cause::{
    CanMergeCauses as _, CauseReconcilerComponent, ChainNode, DataStateRecognizerComponent,
    FixClearerComponent, LeafTypeProviderComponent, UnimplementedProviderRecognizerComponent,
};
use cargo_cgp_data::{FieldAlreadySet, StepsFix};
use cargo_cgp_leaf::{DataOperationFailure, Leaf, RealLeaf, Resolved, ResolvedClass};
use cargo_cgp_rustc_anchors::AnchorInput;
use cargo_cgp_rustc_call_anchors::AcceptDataCall as _;
use cargo_cgp_wording_wiring::SharedWordings;
use cgp::prelude::*;
use rustc_errors::ErrCode;
use rustc_errors::codes::{E0277, E0308, E0599};
use rustc_span::DUMMY_SP;

/// A context that knows the causes.
struct LeafCx;

delegate_components! {
    LeafCx {
        LeafTypeProviderComponent: UseType<Leaf>,
        [
            CauseReconcilerComponent,
            DataStateRecognizerComponent,
            FixClearerComponent,
            UnimplementedProviderRecognizerComponent,
        ]: SharedWordings,
    }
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
