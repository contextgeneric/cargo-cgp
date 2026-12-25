#![doc = include_str!("../README.md")]
#![feature(rustc_private)]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

// The compiler's internal libraries come from the sysroot through `rustc_private`. The crate that
// holds them all is `rustc_driver`, which a test of this crate needs to link.
extern crate rustc_driver as _;
extern crate rustc_errors;
extern crate rustc_span;

mod drawn;
mod footers;
mod merge;
mod note;
mod render;
mod repeats;

pub use drawn::ChainNodeSet;
pub use footers::rebuild_explain_footers;
pub use merge::MergedDiag;
pub use note::InsertNote;
pub use render::{CanGroupCoalescible, CanRenderBuffer, CoalescedGroups, RenderBlocks};
pub use repeats::merge_repeats;
