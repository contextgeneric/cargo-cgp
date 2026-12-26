//! Which loops of a growing lookup a walk has met, so that it goes through none of them again in
//! every branch.

use crate::repeating_tail;

/// How often a path may hold each stage of a loop that the walk has met before it stops there.
pub const WHOLE_ROUNDS: usize = 2;

/// How often a path has to hold a stage for a loop without a regular round.
pub const IRREGULAR_REPEATS: usize = 8;

/// What tells a requirement from the others of one round of a loop. The arguments of the trait and
/// of the type are left out, since they are what grows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stage<DefId> {
    /// The trait that is required.
    pub trait_did: DefId,
    /// The definition of the type that it is required of, or `None` for a type without one.
    pub head: Option<DefId>,
    /// Whether it is a provider trait on a provider, and not on the way to one.
    pub on_provider: bool,
}

/// The loops that one walk has met, each by its stages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownLoops<DefId> {
    /// The stages of each loop, without an order.
    pub loops: Vec<Vec<Stage<DefId>>>,
}

impl<DefId> Default for KnownLoops<DefId> {
    /// The loops of a walk that has just started: none.
    fn default() -> Self {
        Self { loops: Vec::new() }
    }
}

impl<DefId: Copy + PartialEq> KnownLoops<DefId> {
    /// Learn the loop that `path` ends in ([`loop_at_end`]). A path without one teaches nothing.
    pub fn learn(&mut self, path: &[Stage<DefId>]) {
        let found = loop_at_end(path);
        if !found.is_empty() && !self.loops.contains(&found) {
            self.loops.push(found);
        }
    }

    /// Whether `next`, below `path`, would start one more round of a loop that the walk has met.
    ///
    /// The path has to hold the whole loop, and not `next` alone, because a provider of the loop
    /// can stand on the way to another cause as well, as an aggregate provider does on every step.
    ///
    /// Postcondition: `true` only when `next` is a stage of a loop of which `path` holds each stage
    /// at least [`WHOLE_ROUNDS`] times.
    pub fn is_repeated_by(&self, path: &[Stage<DefId>], next: Stage<DefId>) -> bool {
        self.loops.iter().any(|known| {
            known.contains(&next)
                && known
                    .iter()
                    .all(|stage| repeats(path, *stage) >= WHOLE_ROUNDS)
        })
    }
}

/// How often `path` holds `stage`.
fn repeats<DefId: PartialEq>(path: &[Stage<DefId>], stage: Stage<DefId>) -> usize {
    path.iter().filter(|at| **at == stage).count()
}

/// The stages of the loop that `path` ends in, each once: those on providers, or all of them where
/// none is on a provider.
///
/// The loop is the end of `path` that goes through the same stages round after round
/// ([`repeating_tail()`]). Without such an end, it is made of the stages that `path` holds at least
/// [`IRREGULAR_REPEATS`] times. It is empty when there is neither.
pub fn loop_at_end<DefId: Copy + PartialEq>(path: &[Stage<DefId>]) -> Vec<Stage<DefId>> {
    let mut stages: Vec<Stage<DefId>> = Vec::new();
    let tail = repeating_tail(path);
    for stage in &path[tail.unwrap_or(0)..] {
        let counts = tail.is_some() || repeats(path, *stage) >= IRREGULAR_REPEATS;
        if counts && !stages.contains(stage) {
            stages.push(*stage);
        }
    }
    if stages.iter().any(|stage| stage.on_provider) {
        stages.retain(|stage| stage.on_provider);
    }
    stages
}
