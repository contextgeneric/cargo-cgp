#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod quoted_list;
mod required_type;
mod with_arguments;

pub use quoted_list::quoted_list;
pub use required_type::required_type;
pub use with_arguments::with_arguments;
