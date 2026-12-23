#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod chain;

pub use chain::{Origin, postprocess_fragments, postprocess_message};
