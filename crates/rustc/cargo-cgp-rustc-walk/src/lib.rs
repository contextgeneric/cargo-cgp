#![doc = include_str!("../README.md")]
#![feature(rustc_private)]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

// The compiler's internal libraries come from the sysroot through `rustc_private`. The crate that
// holds them all is `rustc_driver`, which a test of this crate needs to link.
extern crate rustc_data_structures;
extern crate rustc_driver as _;
extern crate rustc_middle;
extern crate rustc_span;

mod entry;
mod identity;
mod machinery;
mod node_key;
mod open_lookup;
mod type_shape;
mod unsettled;

pub use entry::{ResolveLeaves, ResolveProviderLeaves, SeedClass, WalkOverflow, class_for};
pub use identity::{EraseRegions, HashNode, HashObligation};
pub use machinery::{
    ReadFieldSupertrait, RecognizeCheckTraits, RecognizeDelegateComponent, RecognizeHasField,
};
pub use node_key::{NodeKey, pred_fingerprint};
pub use open_lookup::{TrimUnknownTail, trim_open_lookup};
pub use type_shape::{
    CompareParts, CountParts, ReadAdtHead, ReadHolderKind, is_held_in, written_size,
};
pub use unsettled::{FindErrorType, FindPlaceholder};
