//! Following a lookup that grows only as far as it can still show something new.

use cgp::prelude::*;

/// Over how many rounds a requirement has to grow before the walk asks whether the compiler gives
/// up on it. They are enough to name the lookup by its first two.
pub const GROWING_ROUNDS: usize = 3;

/// By how many parts a requirement may grow over [`GROWING_ROUNDS`] rounds before the walk stops at
/// it. Each step that the walk takes writes its requirement out, so a type that doubles would
/// otherwise fill the memory. A lookup that grows by a fixed amount passes the limit only when that
/// amount is more than a thousand parts.
pub const MAX_GROWTH: usize = 4096;

/// Telling which requirements of a path belong to a lookup that grows.
#[cgp_module(CanFollowGrowth)]
#[use_type(
    HasObligationType.Obligation,
    HasTraitRefType.TraitRef,
    HasDefIdType.DefId,
    HasTyType.Ty,
    HasBoundPartsType.{open BoundParts},
)]
#[uses(
    CanJudgeObligation,
    CanNameCut,
    CanReadComponentKey,
    CanReadTypeHead,
    CanMeasureObligation,
    CanCheckOverflow
)]
pub mod follow_growth {
    use cargo_cgp_facts::{
        BoundParts, CanReadComponentKey, HasBoundPartsType, HasDefIdType, HasObligationType,
        HasTraitRefType, HasTyType,
    };

    use crate::{
        CanCheckOverflow, CanJudgeObligation, CanMeasureObligation, CanNameCut, CanReadTypeHead,
        GROWING_ROUNDS, KnownLoops, MAX_GROWTH, Stage,
    };

    /// The stage of a loop that `at` is.
    pub fn stage_of(&self, at: Obligation) -> Stage<DefId> {
        let asked = self.asked_parts(at);
        Stage {
            trait_did: asked.trait_did,
            head: self.type_head(asked.owner),
            on_provider: self.component_key_of(asked.trait_did).is_some() && !self.is_routing(at),
        }
    }

    /// Whether `next`, below `path`, belongs to a lookup that grows without an end: it is larger
    /// than the last requirement of its stage, which was larger than the one before, over
    /// [`GROWING_ROUNDS`] rounds, and either the compiler gives up on it or it has grown by more
    /// than [`MAX_GROWTH`] parts over those rounds.
    ///
    /// Each further round would cost the solver another search to its limit, and is one more of the
    /// same. Neither sign is enough alone: a chain that ends can grow on its way, and one that
    /// shrinks can be too long for the compiler and still lead to a cause. The compiler does not
    /// give up where a requirement beside the larger one fails, such as a missing field. A type
    /// that doubles is then cut by its size.
    pub fn grows_without_end(&self, path: &[Obligation], next: Obligation) -> bool {
        let stage = self.stage_of(next);
        let mut above = path.iter().rev().filter(|at| self.stage_of(**at) == stage);
        let size_of_next = self.written_size(next);
        let mut larger = size_of_next;
        for _ in 0..GROWING_ROUNDS {
            let Some(size) = above.next().map(|at| self.written_size(*at)) else {
                return false;
            };
            if size >= larger {
                return false;
            }
            larger = size;
        }
        size_of_next - larger > MAX_GROWTH || self.overflows(next)
    }

    /// Learn the loop that `path`, which a guard cut because it grows, ends in.
    pub fn learn_loop(&self, path: &[Obligation], loops: &mut KnownLoops<DefId>) {
        let path: Vec<_> = path.iter().map(|at| self.stage_of(*at)).collect();
        loops.learn(&path);
    }

    /// Whether `next`, below `path`, would start one more round of a loop that the walk has met.
    pub fn is_known_loop(
        &self,
        path: &[Obligation],
        next: Obligation,
        loops: &KnownLoops<DefId>,
    ) -> bool {
        if loops.loops.is_empty() {
            return false;
        }
        let path: Vec<_> = path.iter().map(|at| self.stage_of(*at)).collect();
        loops.is_repeated_by(&path, self.stage_of(next))
    }
}
