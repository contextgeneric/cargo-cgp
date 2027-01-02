//! The abstract type of a root cause.

use cgp::prelude::*;

/// The type of a root cause, which a dependency chain ends at.
#[cgp_type]
pub trait HasLeafType {
    /// A root cause.
    type Leaf;
}
