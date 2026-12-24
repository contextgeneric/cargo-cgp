#![doc = include_str!("../README.md")]
#![feature(rustc_private)]
#![warn(missing_docs)]

// Every crate that links the compiler takes it from this one library, which holds the others.
extern crate rustc_driver as _;
extern crate rustc_span;

mod source;

pub use source::with_source;
