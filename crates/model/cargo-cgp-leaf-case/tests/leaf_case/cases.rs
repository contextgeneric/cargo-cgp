//! Tests for the type-level list of cases that names the cause of a requirement.
//!
//! The list decides by order, so the tests run lists of cases of their own, over a requirement that
//! says which of them claim it. The order of the shipped cases is held by the tests of
//! `cargo-cgp-rustc-context` that classify a requirement which two of them would take, such as
//! those in `leaf_order.rs`.

use std::cell::RefCell;

use cargo_cgp_cause::{HasLeafType, LeafTypeProviderComponent};
use cargo_cgp_claim::{Claim, FirstTake};
use cargo_cgp_facts::{
    DefIdTypeProviderComponent, HasProjectionMismatchType, HasTraitRefType, HasTyType,
    ProjectionMismatch, TraitRefTypeProviderComponent, TyTypeProviderComponent,
};
use cargo_cgp_leaf_case::{LeafCaseClassifier, LeafCaseClassifierComponent};
use cgp::prelude::*;

/// What a case was asked: its number, the requirement, the context, the obligation above, and the
/// required type of the mismatch.
type Asked = (usize, u8, &'static str, Option<u8>, Option<&'static str>);

/// A context that records what its cases were asked.
#[derive(Default, HasField)]
struct Recorder {
    asked: RefCell<Vec<Asked>>,
}

delegate_components! {
    Recorder {
        LeafTypeProviderComponent: UseType<usize>,
        DefIdTypeProviderComponent: UseType<()>,
        TyTypeProviderComponent: UseType<&'static str>,
        // The set of the cases that claim the requirement, as bits.
        TraitRefTypeProviderComponent: UseType<u8>,
    }
}

/// The case with a number, which claims a requirement whose bit of that number is set.
struct ClaimBit<const N: usize>;

#[cgp_impl(ClaimBit<N>)]
#[use_type(
    HasLeafType.{Leaf = usize},
    HasTyType.{Ty = &'static str},
    HasTraitRefType.{TraitRef = u8},
    HasProjectionMismatchType.{open ProjectionMismatch},
)]
impl<const N: usize> LeafCaseClassifier {
    fn classify_leaf_case(
        &self,
        #[implicit] asked: &RefCell<Vec<Asked>>,
        bound: TraitRef,
        context: Ty,
        parent: Option<TraitRef>,
        mismatch: Option<&ProjectionMismatch>,
    ) -> Option<Claim<Leaf>> {
        let required = mismatch.map(|mismatch| mismatch.expected);
        asked
            .borrow_mut()
            .push((N, bound, context, parent, required));
        (bound & (1 << N) != 0).then(|| claim(N))
    }
}

/// What case `n` makes of a requirement that it claims: the odd ones drop it.
fn claim(n: usize) -> Claim<usize> {
    if n % 2 == 1 {
        Claim::Drop
    } else {
        Claim::Take(n)
    }
}

/// The claim of `Cases` on `bound`, with the cases that were asked. Checks that each was asked
/// about the same requirement, with all that is known of it.
fn classify<Cases: LeafCaseClassifier<Recorder>>(bound: u8) -> (Option<Claim<usize>>, Vec<usize>) {
    let cx = Recorder::default();
    let mismatch = ProjectionMismatch::<Recorder> {
        trait_ref: bound,
        trait_did: (),
        owner: "App",
        assoc_did: (),
        alias: "App::Error",
        expected: "AppError",
    };
    let claim = Cases::classify_leaf_case(&cx, bound, "App", Some(7), Some(&mismatch));
    let asked = cx.asked.into_inner();
    for &(case, found, context, parent, required) in &asked {
        let known = (found, context, parent, required);
        assert_eq!(
            known,
            (bound, "App", Some(7), Some("AppError")),
            "case {case}"
        );
    }
    (claim, asked.into_iter().map(|(case, ..)| case).collect())
}

type Three = FirstTake<Product![ClaimBit<0>, ClaimBit<1>, ClaimBit<2>]>;

// Property: `FirstTake`'s, for `classify_leaf_case`, over every set of claiming cases in a list of
//   three. A case that drops the requirement ends the list as one that takes it does.
#[test]
fn the_first_claim_decides_and_ends_the_list() {
    for bound in 0..8 {
        let first = (0..3).find(|n| bound & (1 << n) != 0);
        let asked: Vec<usize> = (0..3)
            .take_while(|n| first.is_none_or(|first| *n <= first))
            .collect();
        assert_eq!(
            classify::<Three>(bound),
            (first.map(claim), asked),
            "claimed by {bound:03b}"
        );
    }
}
