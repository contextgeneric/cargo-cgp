#![doc = include_str!("../README.md")]
#![feature(rustc_private)]
#![warn(missing_docs)]

// Every crate that links the compiler takes it from this one library, which holds the others.
extern crate rustc_driver;
extern crate rustc_interface;
extern crate rustc_middle;
extern crate rustc_session;
extern crate rustc_span;

mod cgp_flags;
mod compile;
mod source;

pub use compile::with_tcx;
pub use source::with_source;
