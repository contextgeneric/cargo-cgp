#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod bound_leaf_shape;
mod coalesce;
mod leaf;
mod real_leaf;
mod rejected_derive;
mod resolved;

pub use bound_leaf_shape::{BoundLeafFacts, BoundLeafShape, bound_leaf_shape};
pub use coalesce::coalesce_underived_fields;
pub use leaf::Leaf;
pub use real_leaf::RealLeaf;
pub use rejected_derive::follows_rejected_derive;
pub use resolved::{
    BuilderStepFailure, ConsumerFailure, DataOperationFailure, ProviderFailure, Resolved,
    ResolvedClass, WrapperFailure,
};
