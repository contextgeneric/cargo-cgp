//! Reading from the compiler what the decision on an overlap with a dispatched trait asks.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/dispatch-overlaps.md`.

use cargo_cgp_dispatch_overlaps::{WalkBoundRecognizer, WalkBoundRecognizerComponent};
use cargo_cgp_facts::HasDefIdType;
use cgp::prelude::*;
use rustc_span::def_id::DefId;

use crate::resolve::query::{HasTcx, dispatch_walk_method};

/// Reads the clauses of the impl, and asks of each trait that they name whether it is a walk.
#[cgp_impl(new ReadWalkClauses)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> WalkBoundRecognizer {
    fn has_walk_bound(&self, impl_did: DefId) -> bool {
        let tcx = self.tcx();
        tcx.clauses_of(impl_did)
            .instantiate_identity(tcx)
            .into_iter()
            .filter_map(|(clause, _)| clause.skip_norm_wip().as_trait_clause())
            .any(|clause| dispatch_walk_method(tcx, clause.def_id()).is_some())
    }
}
