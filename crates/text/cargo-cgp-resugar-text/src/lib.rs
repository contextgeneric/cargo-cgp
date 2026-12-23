#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod passes;
mod resugar_list;
mod resugar_path;
mod resugar_symbol;
mod spine;

pub use passes::{ResugarLists, ResugarPath, ResugarSymbol};
pub use resugar_list::resugar_lists;
pub use resugar_path::resugar_path;
pub use resugar_symbol::resugar_symbol;
pub use spine::scan_head_tail;
