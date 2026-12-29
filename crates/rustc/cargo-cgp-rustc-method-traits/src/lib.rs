#![doc = include_str!("../README.md")]
#![feature(rustc_private)]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

// The compiler's internal libraries come from the sysroot through `rustc_private`. The crate that
// holds them all is `rustc_driver`, which a test of this crate needs to link.
extern crate rustc_driver as _;
extern crate rustc_hir;
extern crate rustc_middle;
extern crate rustc_span;

mod is_trait_in_scope;
mod trait_items_named;
mod traits_meant;
mod traits_with_method;

pub use is_trait_in_scope::is_trait_in_scope;
pub use trait_items_named::trait_items_named;
pub use traits_meant::{traits_meant, traits_meant_among};
pub use traits_with_method::{SearchTraitsWithMethod, traits_with_method};
