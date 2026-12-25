//! Reading from the compiler what the decision on an overlap with a dispatched trait asks.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/dispatch-overlaps.md`.

use cargo_cgp_dispatch_overlaps::{WalkBoundRecognizer, WalkBoundRecognizerComponent};
use cargo_cgp_facts::HasDefIdType;
use cargo_cgp_rustc_dispatch_walks::bounds_dispatch_walk;
use cargo_cgp_rustc_handle::HasTcx;
use cgp::prelude::*;
use rustc_span::def_id::DefId;

/// Reads the clauses of the impl, as [`bounds_dispatch_walk`] does.
#[cgp_impl(new ReadWalkClauses)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> WalkBoundRecognizer {
    fn has_walk_bound(&self, impl_did: DefId) -> bool {
        bounds_dispatch_walk(self.tcx(), impl_did)
    }
}
