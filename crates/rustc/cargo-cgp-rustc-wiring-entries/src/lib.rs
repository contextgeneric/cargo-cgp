#![doc = include_str!("../README.md")]
#![feature(rustc_private)]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

// The compiler's internal libraries come from the sysroot through `rustc_private`. The crate that
// holds them all is `rustc_driver`, which a test of this crate needs to link.
extern crate rustc_driver as _;
extern crate rustc_hir;
extern crate rustc_infer;
extern crate rustc_middle;
extern crate rustc_span;
extern crate rustc_trait_selection;

mod impl_delegate_type;
mod namespace_delegate;
mod type_statement;
mod wiring_entries;

pub use impl_delegate_type::{ReadDelegateItem, impl_delegate_type};
pub use namespace_delegate::{ResolveForwarding, namespace_delegate};
pub use type_statement::key_of_statement;
pub use wiring_entries::{
    ListEntriesFromImpls, RecognizeDelegateComponent, local_wiring_entries, may_be_for_type,
    wiring_entries,
};
