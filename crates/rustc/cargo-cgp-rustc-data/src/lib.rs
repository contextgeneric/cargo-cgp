#![doc = include_str!("../README.md")]
#![feature(rustc_private)]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

// The compiler's internal libraries come from the sysroot through `rustc_private`. The crate that
// holds them all is `rustc_driver`, which a test of this crate needs to link.
extern crate rustc_driver as _;
extern crate rustc_middle;
extern crate rustc_span;

mod data;
mod readers;
mod similar_variant;

pub use data::{
    CompareVariantNames, DecodeTag, FindToOptional, LookUpCounterpart, ReadDataTraitBound,
    ReadDeclaredKind, ReadRequiredMapper, SearchBuilderSteps, SearchTraitItems, derive_applies,
};
pub use readers::DataReaders;
pub use similar_variant::similar_variant;
