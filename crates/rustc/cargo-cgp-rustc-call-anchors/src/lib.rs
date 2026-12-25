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

mod bound_call;
mod data_call;
mod find_call;
mod provider_call;
mod unbounded;

pub use bound_call::BoundCall;
pub use data_call::{AcceptDataCall, DataCall};
pub use find_call::{CallSite, DispatchCall};
pub use provider_call::ProviderCall;
pub use unbounded::UnboundedReceiver;
