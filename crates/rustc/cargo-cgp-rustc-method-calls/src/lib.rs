#![doc = include_str!("../README.md")]
#![feature(rustc_private)]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

// The compiler's internal libraries come from the sysroot through `rustc_private`. The crate that
// holds them all is `rustc_driver`, which a test of this crate needs to link.
extern crate rustc_driver as _;
extern crate rustc_hir;
extern crate rustc_middle;
extern crate rustc_span;

mod left_out_context;
mod method_calls;

pub use left_out_context::{
    CanFindLeftOutContext, CountArguments, LeftOutContextFinder, LeftOutContextFinderComponent,
};
pub use method_calls::{MethodCall, is_about_call, method_calls_at};
