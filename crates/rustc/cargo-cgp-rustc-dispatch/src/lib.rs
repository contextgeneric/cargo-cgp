#![doc = include_str!("../README.md")]
#![feature(rustc_private)]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

// The compiler's internal libraries come from the sysroot through `rustc_private`. The crate that
// holds them all is `rustc_driver`, which a test of this crate needs to link.
extern crate rustc_driver as _;
extern crate rustc_middle;
extern crate rustc_span;

mod dispatch_mismatch;
mod dispatch_payload;
mod readers;

pub use dispatch_mismatch::RecognizeUseContextByDefId;
pub use dispatch_payload::{
    LookUpImplsOfKind, ReadFirstPayload, ReadVariantNames, RecognizeByOrphanRule,
    RecognizeByWalkImpl,
};
pub use readers::DispatchReaders;
