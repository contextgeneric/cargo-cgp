#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod footer;
mod rebuild;

pub use footer::{
    explain_footer_codes, explain_list_text, explain_pointer_text, is_explain_footer_text,
    is_explain_list_text,
};
pub use rebuild::rebuild_footer;
