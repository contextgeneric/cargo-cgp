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

mod enclosing_trait_impl;
mod impl_bounds;
mod impl_header;
mod impls_declaring_param_at;
mod local_trait_impls;
mod owner_has_impl_of;

pub use enclosing_trait_impl::enclosing_trait_impl;
pub use impl_bounds::ReadImplClauses;
pub use impl_header::ReadImplTraitRef;
pub use impls_declaring_param_at::impls_declaring_param_at;
pub use local_trait_impls::{ListImplsBySpan, local_trait_impls};
pub use owner_has_impl_of::{FindOwnerAmongImpls, owner_has_impl_of};
