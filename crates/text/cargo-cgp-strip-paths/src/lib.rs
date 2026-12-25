#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod ambiguous;
mod strip_modules;

pub use ambiguous::AmbiguousNames;
pub use strip_modules::{CGP_ENCODING_NAMES, strip_module_paths, strip_unambiguous_paths};
