#![doc = include_str!("../README.md")]
#![feature(rustc_private)]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

// The compiler's internal libraries come from the sysroot through `rustc_private`. The crate that
// holds them all is `rustc_driver`, which a test of this crate needs to link.
extern crate rustc_ast;
extern crate rustc_driver as _;
extern crate rustc_hir;
extern crate rustc_infer;
extern crate rustc_middle;
extern crate rustc_span;

mod body_mistake;
mod bound_name;
mod named_lifetimes;
mod readers;

pub use body_mistake::{
    AskSolverForFormatting, AskSolverForLogValue, ReadAliasKind, ReadLogCalls, ReadMatchOfError,
    ReadQualifiedCalls, ReadRaiseClauses, ReadSignatureOutput, ReadTryDesugarings,
    RecognizeErrorTraitByCrate,
};
pub use named_lifetimes::NameErasedLifetimes;
pub use readers::BodyMistakeReaders;
