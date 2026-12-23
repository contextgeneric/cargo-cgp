#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod missing_field;
mod pass;

pub use missing_field::{context_has_hasfield_impls, rewrite_missing_fields};
pub use pass::RewordMissingField;
