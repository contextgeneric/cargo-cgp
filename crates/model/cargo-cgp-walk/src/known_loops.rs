//! Which loops a walk has met in a lookup that grows or that it gave up, so that it goes through
//! none of them again in every branch.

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

/// How the walk ended in a loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoopEnd {
    /// The walk reached a limit, and nothing showed that the lookup grows.
    GivenUp,
    /// The lookup was seen to grow.
    Grows,
}

/// A loop that a walk has met.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownLoop<DefId> {
    /// The stages of the loop, without an order.
    pub stages: Vec<Stage<DefId>>,
    /// How the walk ended in it: `Grows` once one of its branches was seen to grow.
    pub end: LoopEnd,
}

/// The loops that one walk has met.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownLoops<DefId> {
    /// Each loop, once.
    pub loops: Vec<KnownLoop<DefId>>,
}

impl<DefId> Default for KnownLoops<DefId> {
    /// The loops of a walk that has just started: none.
    fn default() -> Self {
        Self { loops: Vec::new() }
    }
}

impl<DefId: Copy + PartialEq> KnownLoops<DefId> {
    /// Learn the loop that `path` ends in ([`loop_at_end`]), where the walk ended as `end`. A path
    /// without a loop teaches nothing, and a loop that has grown once stays one that grows.
    pub fn learn(&mut self, path: &[Stage<DefId>], end: LoopEnd) {
        let stages = loop_at_end(path);
        if stages.is_empty() {
            return;
        }
        match self.loops.iter_mut().find(|known| known.stages == stages) {
            None => self.loops.push(KnownLoop { stages, end }),
            Some(known) if end == LoopEnd::Grows => known.end = end,
            Some(_) => {}
        }
    }

    /// How the walk ended in the loop of which `next`, below `path`, would start one more round.
    /// `None` when it would start no round of a loop that the walk has met.
    ///
    /// The path has to hold the whole loop, and not `next` alone, because a provider of the loop
    /// can stand on the way to another cause as well, as an aggregate provider does on every step.
    ///
    /// Postcondition: an end only when `next` is a stage of a loop of which `path` holds each stage
    /// at least [`WHOLE_ROUNDS`] times. Of several such loops, one that grows decides.
    pub fn end_of_repeated(&self, path: &[Stage<DefId>], next: Stage<DefId>) -> Option<LoopEnd> {
        let repeated = |known: &&KnownLoop<DefId>| {
            let mut stages = known.stages.iter();
            known.stages.contains(&next)
                && stages.all(|stage| repeats(path, *stage) >= WHOLE_ROUNDS)
        };
        let mut ends = self.loops.iter().filter(repeated).map(|known| known.end);
        let first = ends.next()?;
        let grows = first == LoopEnd::Grows || ends.any(|end| end == LoopEnd::Grows);
        Some(if grows { LoopEnd::Grows } else { first })
    }

    /// The round of a growing lookup that the end of `route` is in, from zero: the most whole
    /// rounds that the route goes through of one of the loops that grow. A loop that was given up
    /// counts for nothing, since its steps can be the items of a long list.
    pub fn round_of(&self, route: &[Stage<DefId>]) -> usize {
        let growing = self
            .loops
            .iter()
            .filter(|known| known.end == LoopEnd::Grows);
        growing
            .map(|known| rounds_before_end(route, &known.stages))
            .max()
            .unwrap_or(0)
    }
}

/// How often `path` holds `stage`.
fn repeats<DefId: PartialEq>(path: &[Stage<DefId>], stage: Stage<DefId>) -> usize {
    path.iter().filter(|at| **at == stage).count()
}

/// How many whole rounds of the loop of `stages` the route to a cause goes through before the round
/// that the cause is found in.
///
/// A round holds each stage of the loop at least once, in any order. So a stage of the loop that
/// also stands on another way, as an aggregate provider does, makes no round alone.
///
/// Postcondition: zero when `route` ends within the first round or never enters the loop, and else
/// the number of rounds that it completes and goes on from, to another stage of the loop.
pub fn rounds_before_end<DefId: PartialEq>(
    route: &[Stage<DefId>],
    stages: &[Stage<DefId>],
) -> usize {
    let mut rounds = 0;
    let mut met: Vec<&Stage<DefId>> = Vec::new();
    for stage in route.iter().filter(|stage| stages.contains(stage)) {
        if met.len() == stages.len() {
            rounds += 1;
            met.clear();
        }
        if !met.contains(&stage) {
            met.push(stage);
        }
    }
    rounds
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
