//! How the walk below a node ended.

use cargo_cgp_wiring_overflow::WiringOverflow;

use crate::LoopEnd;

/// How the walk below a node ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WalkEnd {
    /// Every branch ran to its leaves, so the result may be kept.
    Complete,
    /// A branch stopped at a limit of the walk, and nothing shows that it grows. Its lookup may end
    /// further down, so nothing is said of it.
    GivenUp,
    /// A guard cut a branch, for this reason: the obligation met again (a cycle), or one that only
    /// grows (a growing lookup). A wiring overflow is worded from it.
    Cut(WiringOverflow),
}

impl WalkEnd {
    /// The end of a node with two branches, of which the first ended as `self` and the other as
    /// `later`.
    ///
    /// Postcondition: a cycle wins over growth, since it explains a lookup that never resolves
    /// better, growth wins over a branch that was given up, and that one over a complete branch.
    /// Of two of one kind, `self` stays.
    pub fn joined_with(self, later: Self) -> Self {
        if later.rank() > self.rank() {
            later
        } else {
            self
        }
    }

    /// Which end wins where two branches meet: the one with the higher rank.
    fn rank(&self) -> u8 {
        match self {
            Self::Complete => 0,
            Self::GivenUp => 1,
            Self::Cut(WiringOverflow::Growing { .. }) => 2,
            Self::Cut(WiringOverflow::Cycle { .. }) => 3,
        }
    }

    /// How the loop ended that the walk stopped in, for an end whose steps go on: one that grows,
    /// or one that was given up. A cycle leads back to a step that the walk is already below, so it
    /// is no such loop.
    pub fn loop_end(&self) -> Option<LoopEnd> {
        match self {
            Self::GivenUp => Some(LoopEnd::GivenUp),
            Self::Cut(WiringOverflow::Growing { .. }) => Some(LoopEnd::Grows),
            Self::Complete | Self::Cut(WiringOverflow::Cycle { .. }) => None,
        }
    }

    /// The first larger requirement of a lookup that grows, when the walk stopped in one and found
    /// what grows.
    pub fn first_larger(&self) -> Option<&str> {
        match self {
            Self::Cut(WiringOverflow::Growing { larger, .. }) => larger.as_deref(),
            Self::Complete | Self::GivenUp | Self::Cut(WiringOverflow::Cycle { .. }) => None,
        }
    }

    /// Why a guard cut the walk, when one did.
    pub fn into_cut(self) -> Option<WiringOverflow> {
        match self {
            Self::Cut(reason) => Some(reason),
            Self::Complete | Self::GivenUp => None,
        }
    }
}
