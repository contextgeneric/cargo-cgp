//! Following a lookup that grows only as far as it can still show something new.

use cgp::prelude::*;

/// Over how many rounds a requirement has to grow before the walk asks whether the compiler gives
/// up on it. They are enough to name the lookup by its first two.
pub const GROWING_ROUNDS: usize = 3;

/// Among how many earlier requirements of its stage the walk looks for those that a requirement has
/// grown out of. A lookup can go through a few forms in turn, such as a pair that it swaps at each
/// step, and then holds only the requirement that is one turn back. The window covers four forms.
pub const GROWTH_WINDOW: usize = 4 * GROWING_ROUNDS;

/// By how many parts a requirement may grow over [`GROWING_ROUNDS`] rounds before the walk stops at
/// it. Each step that the walk takes writes its requirement out, so a type that doubles would
/// otherwise fill the memory. A lookup that grows by a fixed amount passes the limit only when that
/// amount is more than a thousand parts.
pub const MAX_GROWTH: usize = 4096;

/// How many parts a requirement may have before the walk stops at it, whatever it has grown out of.
/// The label of a step writes its requirement out, so one that is much larger would fill the
/// memory. A chain that doubles a type at each step and ends passes the limit after about twenty
/// steps.
pub const MAX_SIZE: usize = 1 << 20;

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
    CanCompareObligations,
    CanCheckOverflow
)]
pub mod follow_growth {
    use cargo_cgp_facts::{
        BoundParts, CanReadComponentKey, HasBoundPartsType, HasDefIdType, HasObligationType,
        HasTraitRefType, HasTyType,
    };

    use crate::{
        CanCheckOverflow, CanCompareObligations, CanJudgeObligation, CanMeasureObligation,
        CanNameCut, CanReadTypeHead, GROWING_ROUNDS, GROWTH_WINDOW, KnownLoops, MAX_GROWTH,
        MAX_SIZE, Stage,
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

    /// Whether `next`, below `path`, belongs to a lookup that grows without an end: it
    /// [holds](CanCompareObligations::is_held_in) [`GROWING_ROUNDS`] earlier and smaller
    /// requirements of its stage, of the last [`GROWTH_WINDOW`], and either the compiler gives up
    /// on it or it is larger than the first of those by more than [`MAX_GROWTH`] parts. A
    /// requirement of more than [`MAX_SIZE`] parts counts too, since the walk cannot write it out.
    ///
    /// Each further round would cost the solver another search to its limit, and is one more of the
    /// same. These are the reasons for each sign:
    ///
    /// - **What it holds:** a chain that uses up a list can grow in another part, be too long for
    ///   the compiler, and still end, at a cause or without one. Its requirements do not hold the
    ///   earlier ones, since the list gets shorter.
    /// - **The compiler:** a chain that wraps its value a few times and then ends holds the earlier
    ///   ones too, and the compiler answers for it.
    /// - **The size:** the compiler does not give up where a requirement beside the larger one
    ///   fails, such as a missing field. A type that doubles is then cut by its size.
    pub fn grows_without_end(&self, path: &[Obligation], next: Obligation) -> bool {
        let stage = self.stage_of(next);
        let size_of_next = self.written_size(next);
        if size_of_next > MAX_SIZE {
            return true;
        }
        let outgrown = path
            .iter()
            .rev()
            .filter(|at| self.stage_of(**at) == stage)
            .take(GROWTH_WINDOW)
            .map(|at| (*at, self.written_size(*at)))
            .filter(|(at, size)| *size < size_of_next && self.is_held_in(*at, next))
            .nth(GROWING_ROUNDS - 1);
        outgrown.is_some_and(|(_, size)| size_of_next - size > MAX_GROWTH || self.overflows(next))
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
