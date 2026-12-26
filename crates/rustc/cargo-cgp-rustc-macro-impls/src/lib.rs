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

mod cgp_macro_span;
mod context_param;

pub use cgp_macro_span::is_from_macro_of_cgp;
pub use context_param::{
    ReadContextParam, RecognizeByExpansion, context_param_span, has_context_param,
    is_cgp_auto_dispatch_impl, is_cgp_builder_impl, is_cgp_definition_impl,
};
