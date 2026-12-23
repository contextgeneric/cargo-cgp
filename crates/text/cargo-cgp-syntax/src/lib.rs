#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod spelling;
mod string_literal;

pub use spelling::{is_ident, is_primitive_type};
pub use string_literal::{code_chars, string_literal_end};
