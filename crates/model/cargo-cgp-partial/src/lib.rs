#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod partial_value;

pub use partial_value::{PartialKind, PartialValue};
