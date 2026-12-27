#![doc = include_str!("../README.md")]
#![feature(rustc_private)]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

// The compiler's internal libraries come from the sysroot through `rustc_private`. The crate that
// holds them all is `rustc_driver`, which a test of this crate needs to link.
extern crate rustc_driver as _;
extern crate rustc_errors;
extern crate rustc_hir;
extern crate rustc_infer;
extern crate rustc_middle;
extern crate rustc_span;
extern crate rustc_trait_selection;

mod declarable_bound;
mod declared_bound;
mod definition;
mod readers;
mod use_type_misspelling;

pub use declarable_bound::{CheckTraitAndLifetimes, WalkBoundArguments};
pub use definition::{
    PrintBoundOnSelf, PrintBoundsAsErrors, ReadAssociatedTypes, ReadBlanketImpls,
    ReadImplsWithContextParam, ReadItemsAround, ReadResolvedPaths, ReadSourceBefore,
    ReadTraitClauses, ReadUnresolvedTypes, SearchTraits,
};
pub use readers::UndeclaredRequirementReaders;
pub use use_type_misspelling::ReshapeUseTypeMisspellings;
