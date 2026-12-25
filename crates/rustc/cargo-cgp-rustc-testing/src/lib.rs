#![doc = include_str!("../README.md")]
#![feature(rustc_private)]
#![warn(missing_docs)]

// The compiler's internal libraries come from the sysroot through `rustc_private`.
extern crate rustc_driver;
extern crate rustc_hir;
extern crate rustc_interface;
extern crate rustc_middle;
extern crate rustc_session;
extern crate rustc_span;

mod cgp_flags;
mod compile;
mod definition;
mod place;
mod source;
mod subject;

pub use compile::{with_expanded_tcx, with_resolved_tcx, with_tcx};
pub use definition::definition_of;
pub use place::{last_place_of, place_of};
pub use source::with_source;
pub use subject::{bound_on, trait_named, with_subject};
