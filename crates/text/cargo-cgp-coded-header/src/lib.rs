#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod class_code;
mod split_code;

pub use class_code::carries_class_code;
pub use split_code::split_code;
