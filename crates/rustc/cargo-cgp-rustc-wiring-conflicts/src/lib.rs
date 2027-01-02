#![doc = include_str!("../README.md")]
#![feature(rustc_private)]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

// The compiler's internal libraries come from the sysroot through `rustc_private`. The crate that
// holds them all is `rustc_driver`, which a test of this crate needs to link.
extern crate rustc_driver as _;
extern crate rustc_infer;
extern crate rustc_middle;
extern crate rustc_span;
extern crate rustc_trait_selection;

mod conflict;
mod macro_call;
mod orphan;
mod readers;

pub use conflict::{
    CompareImplsByUnifying, CompareKeysByUnifying, DescribeLookupTrait, RecognizeIsProviderFor,
};
pub use macro_call::CompareExpansions;
pub use orphan::{ListOrphanImpls, ReadTriggerOfTableParam, RecognizeByMacroDefinition};
pub use readers::WiringConflictReaders;
