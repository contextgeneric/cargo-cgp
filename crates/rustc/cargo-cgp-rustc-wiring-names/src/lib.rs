#![doc = include_str!("../README.md")]
#![feature(rustc_private)]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

// The compiler's internal libraries come from the sysroot through `rustc_private`. The crate that
// holds them all is `rustc_driver`, which a test of this crate needs to link.
extern crate rustc_driver as _;
extern crate rustc_errors;
extern crate rustc_hir;
extern crate rustc_middle;
extern crate rustc_span;

mod apply_actions;
mod elided_lifetimes;
mod name_readers;
mod name_resolution;
mod provider_header;
mod readers;
mod scope;
mod slot;
mod statement_key;
mod use_place;

pub use apply_actions::ApplyNameActions;
pub use elided_lifetimes::ReshapeElidedLifetimes;
pub use name_readers::WiringNameReaders;
pub use name_resolution::ReshapeNameResolutionErrors;
pub use readers::{
    CompareEntries, CompareSourceFiles, CompareWithStatementBound, CountPathsInModules,
    FindConsumerOfMarker, FindFirstUse, ListImplementors, PrintAsCompiler, ReadHeaderFromHir,
    ReadKeyFromSource, ReadMarkerImplBeside, ReadOwnGenerics, ReadSlotsFromHir,
    ReadStatementBounds, ReadTextBeforeImpl, ReadUseItems, SearchDefiningCrate, SearchDefinitions,
    SearchKeyModules, SearchProviderTraits,
};
