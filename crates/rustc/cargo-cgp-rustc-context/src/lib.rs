#![doc = include_str!("../README.md")]
#![feature(rustc_private)]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

// The compiler's internal libraries come from the sysroot through `rustc_private`. The crate that
// holds them all is `rustc_driver`, which a test of this crate needs to link.
extern crate rustc_data_structures;
extern crate rustc_driver as _;
extern crate rustc_hir;
extern crate rustc_middle;
extern crate rustc_span;

mod anchor_list;
mod cache;
mod class_wiring;
mod ctx;
mod fact_wiring;
mod leaf;
mod walk_wiring;

pub use anchor_list::Anchors;
pub use cache::{RustcCache, RustcWalkTypes};
pub use ctx::RustcCx;
