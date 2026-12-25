#![doc = include_str!("../README.md")]
#![feature(rustc_private)]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

// The compiler's internal libraries come from the sysroot through `rustc_private`. The crate that
// holds them all is `rustc_driver`, which a test of this crate needs to link.
extern crate rustc_driver as _;
extern crate rustc_middle;

mod spine;

pub use spine::{
    DecodeSymbolFromTy, RecognizeNilByDefId, SplitPathCons, decode_index, decode_symbol, is_nil,
    is_path_cons, path_cons_parts, trim_unknown_path_tail,
};
