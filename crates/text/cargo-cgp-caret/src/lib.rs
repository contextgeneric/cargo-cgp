#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod caret;

pub use caret::{CaretPlace, Operand, caret_place, is_about_call};
