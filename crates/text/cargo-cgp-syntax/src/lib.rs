#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod spelling;
mod string_literal;
mod type_arguments;
mod type_opening;

pub use spelling::{is_ident, is_primitive_type};
pub use string_literal::{code_chars, string_literal_end};
pub use type_arguments::{last_segment, split_generics, split_once_top_level, split_top_level};
pub use type_opening::{after_opening, find_opening, opening_len};
