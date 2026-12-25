#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod candidates;

pub use candidates::{RUSTC_CANDIDATE_LIMIT, bound_candidate_list};
