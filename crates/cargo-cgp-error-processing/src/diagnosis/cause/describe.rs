//! Wording a cause.

use cgp::prelude::*;

use crate::diagnosis::cause::HasLeafType;

/// Wording a cause in one sentence.
#[cgp_component(CauseDescriber)]
pub trait CanDescribeCause<Cause> {
    /// The one sentence that states `cause`, without its code.
    fn describe_cause(&self, cause: &Cause) -> String;

    /// The `CGP-E1xx` code of `cause`.
    fn cause_code(&self, cause: &Cause) -> &'static str;
}

/// The terminal root-cause leaf as it appears in the dependency tree: its sentence with its code
/// prefixed. The `root cause:` note lead repeats the same text and code.
#[cgp_fn]
#[uses(CanDescribeCause<Leaf>)]
#[use_type(HasLeafType.Leaf)]
pub fn dependency_tree_leaf(&self, leaf: &Leaf) -> String {
    format!("[{}] {}", self.cause_code(leaf), self.describe_cause(leaf))
}
