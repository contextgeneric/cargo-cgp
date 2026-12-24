//! What a resolved check failure's dependency chain bottoms out on.
//!
//! These are the rustc-free leaf types the driver's typed resolver produces and the
//! [wording](super::wording) turns into diagnostic text. They carry only owned `String`s, no
//! compiler handles, so they outlive the inference contexts the driver reads them from and are
//! exercised by plain unit tests. Each variant of [`Leaf`] holds a struct of the same name, from
//! the crate of its domain under `crates/domain/`. Each domain has an enum of its own causes, which
//! widens into [`Leaf`].
//!
//! The shape of an ordinary bound is decided here too, over facts the driver reads.

mod bound_leaf_shape;
mod real_leaf;
mod variants;

pub use bound_leaf_shape::*;
pub use real_leaf::*;
pub use variants::*;
