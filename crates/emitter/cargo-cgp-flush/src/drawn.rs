//! The subtrees that a flush has drawn.

use std::collections::HashSet;

use cargo_cgp_cause::ChainNode;
use cargo_cgp_leaf::RealLeaf;

/// The subtrees a flush has already drawn, shared across its blocks so a later one `(*)`-elides
/// what an earlier one showed rather than repeating it.
pub type ChainNodeSet = HashSet<ChainNode<RealLeaf>>;
