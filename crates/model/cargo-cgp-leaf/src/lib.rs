#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod coalesce;
mod explained_read;
mod leaf;
mod one_cause;
mod real_leaf;
mod rejected_derive;
mod resolved;

pub use coalesce::coalesce_underived_fields;
pub use explained_read::without_explained_reads;
pub use leaf::Leaf;
pub use one_cause::{
    NameFieldlessVariantOfLeaf, OmitStepOfLeaf, RecognizeUnimplementedProviderOfLeaf,
};
pub use real_leaf::RealLeaf;
pub use rejected_derive::follows_rejected_derive;
pub use resolved::{
    BuilderStepFailure, ConsumerFailure, DataOperationFailure, ProviderFailure, Resolved,
    ResolvedClass, WrapperFailure,
};
