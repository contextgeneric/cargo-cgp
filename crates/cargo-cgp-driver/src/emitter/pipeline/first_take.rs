//! The impls of [`FirstTake`] for a type-level list of stages.
//!
//! Property: for all lists, `run_stage` returns the first claim in the order of the list and runs
//!   no stage after the one that claims, and `collect_stage` runs every stage's, in that order.

use cargo_cgp_claim::{Claim, FirstTake};
use cgp::core::field::types::{Cons, Nil};
use cgp::prelude::*;

use crate::emitter::pipeline::{HasDiagnosticType, HasReshapeType, Stage, StageComponent};

#[cgp_impl(FirstTake<Nil>)]
#[use_type(HasDiagnosticType.Diagnostic, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle> {
    fn run_stage(&mut self, _handle: Option<Handle>, _diag: &Diagnostic) -> Option<Claim<Reshape>> {
        None
    }
}

#[cgp_impl(FirstTake<Cons<Head, Tail>>)]
#[use_type(HasDiagnosticType.Diagnostic, HasReshapeType.Reshape)]
#[use_provider(Head: Stage<Handle>)]
#[use_provider(FirstTake<Tail>: Stage<Handle>)]
impl<Handle: Copy, Head, Tail> Stage<Handle> {
    fn collect_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) {
        Head::collect_stage(self, handle, diag);
        FirstTake::<Tail>::collect_stage(self, handle, diag);
    }

    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        match Head::run_stage(self, handle, diag) {
            Some(claim) => Some(claim),
            None => FirstTake::<Tail>::run_stage(self, handle, diag),
        }
    }
}
