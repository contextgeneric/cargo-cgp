#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod claim;
mod first_take;

pub use claim::Claim;
pub use first_take::FirstTake;
