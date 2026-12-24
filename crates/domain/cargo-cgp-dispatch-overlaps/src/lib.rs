#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod auto_dispatch_overlap;
mod code;

pub use auto_dispatch_overlap::{
    AutoDispatchOverlap, OverlapTarget, PlanAutoDispatchOverlap, auto_dispatch_overlap_help,
    auto_dispatch_overlap_note, plan_auto_dispatch_overlap,
};
pub use code::AUTO_DISPATCH_OVERLAP;
