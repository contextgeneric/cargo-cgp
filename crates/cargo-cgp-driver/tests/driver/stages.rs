//! Tests for the type-level list of stages that the emitter runs each diagnostic through.
//!
//! The list decides by order, so the tests run lists of stages of their own, over a diagnostic that
//! says which of them claim it. The order of the shipped stages is pinned by the fixtures whose
//! error two stages would claim, such as
//! `tests/ui/lowering/provider-impl-without-macro/provider_impl_without_macro_unit_check.rs`.

use cargo_cgp_claim::{Claim, FirstTake};
use cargo_cgp_driver::emitter::{
    DiagnosticTypeProviderComponent, HasDiagnosticType, HasReshapeType, Reshape, Stage,
    StageComponent,
};
use cargo_cgp_facts::SpanTypeProviderComponent;
use cargo_cgp_plan::{ClassPlan, SpanPolicy};
use cgp::prelude::*;

/// A context that records the stages run on it, by number.
#[derive(Default)]
struct Recorder {
    collected: Vec<usize>,
    ran: Vec<usize>,
}

delegate_components! {
    Recorder {
        // The set of the stages that claim the diagnostic, as bits.
        DiagnosticTypeProviderComponent: UseType<u8>,
        SpanTypeProviderComponent: UseType<()>,
    }
}

/// The stage with a number, which claims a diagnostic whose bit of that number is set.
struct ClaimBit<const N: usize>;

#[cgp_impl(ClaimBit<N>)]
#[use_type(HasDiagnosticType.{Diagnostic = u8}, HasReshapeType.Reshape)]
impl<const N: usize> Stage<()> for Recorder {
    fn collect_stage(&mut self, _handle: Option<()>, _diag: &Diagnostic) {
        self.collected.push(N);
    }

    fn run_stage(&mut self, _handle: Option<()>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        self.ran.push(N);
        (diag & (1 << N) != 0).then(|| claim(N))
    }
}

/// What stage `n` makes of a diagnostic it claims: the odd ones drop it.
fn claim(n: usize) -> Claim<Reshape<Recorder>> {
    if n % 2 == 1 {
        return Claim::Drop;
    }
    let plan = ClassPlan {
        header: format!("claimed by {n}"),
        notes: Vec::new(),
        helps: Vec::new(),
    };
    Claim::Take(Recorder::new_reshape(plan, SpanPolicy::Keep))
}

/// The claim of `Stages` on `diag`, with the stages that ran.
fn run<Stages: Stage<Recorder, ()>>(diag: u8) -> (Option<Claim<Reshape<Recorder>>>, Vec<usize>) {
    let mut cx = Recorder::default();
    let claim = Stages::run_stage(&mut cx, None, &diag);
    (claim, cx.ran)
}

type Three = FirstTake<Product![ClaimBit<0>, ClaimBit<1>, ClaimBit<2>]>;

// Property: `FirstTake`'s, for `run_stage`, over every set of claiming stages in a list of three.
#[test]
fn the_first_claim_decides_and_stops_the_list() {
    for diag in 0..8 {
        let first = (0..3).find(|n| diag & (1 << n) != 0);
        let ran: Vec<usize> = (0..3)
            .take_while(|n| first.is_none_or(|f| *n <= f))
            .collect();
        assert_eq!(
            run::<Three>(diag),
            (first.map(claim), ran),
            "claimed by {diag:03b}"
        );
    }
}

// Property: `FirstTake`'s, for `collect_stage`: every stage records, in the order of the list,
//   whether it would claim the diagnostic or not.
#[test]
fn every_stage_collects_in_order() {
    let mut cx = Recorder::default();
    Three::collect_stage(&mut cx, None, &0b010);
    assert_eq!(cx.collected, [0, 1, 2]);
}

// Property: of two stages that claim one diagnostic, the earlier in the list decides, so exchanging
//   them changes the claim.
#[test]
fn the_order_of_two_claiming_stages_decides() {
    let (drop_first, _) = run::<FirstTake<Product![ClaimBit<1>, ClaimBit<0>]>>(0b11);
    let (take_first, _) = run::<FirstTake<Product![ClaimBit<0>, ClaimBit<1>]>>(0b11);
    assert_eq!(drop_first, Some(Claim::Drop));
    assert_eq!(take_first, Some(claim(0)));
}
