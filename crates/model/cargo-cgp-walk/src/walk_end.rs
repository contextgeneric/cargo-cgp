//! How the walk below a node ended.

use cargo_cgp_wiring_overflow::WiringOverflow;

/// How the walk below a node ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WalkEnd {
    /// Every branch ran to its leaves, so the result may be kept.
    Complete,
    /// A guard cut a branch, for this reason: the obligation met again (a cycle), or one that only
    /// grows (a growing lookup). A wiring overflow is worded from it.
    Cut(WiringOverflow),
}

impl WalkEnd {
    /// The end of a node with two branches, of which the first ended as `self` and the other as
    /// `later`.
    ///
    /// Postcondition: a cycle wins over growth, since it explains a lookup that never resolves
    /// better, and growth wins over a complete branch. Of two of one kind, `self` stays.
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
            Self::Cut(WiringOverflow::Growing { .. }) => 1,
            Self::Cut(WiringOverflow::Cycle { .. }) => 2,
        }
    }

    /// Whether a guard cut a lookup that grows.
    pub fn grows(&self) -> bool {
        matches!(self, Self::Cut(WiringOverflow::Growing { .. }))
    }

    /// Why a guard cut the walk, when one did.
    pub fn into_cut(self) -> Option<WiringOverflow> {
        match self {
            Self::Cut(reason) => Some(reason),
            Self::Complete => None,
        }
    }
}
