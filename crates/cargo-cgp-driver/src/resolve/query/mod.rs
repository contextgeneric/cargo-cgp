//! The compiler readers and solver helpers more than one stage uses. Every module here reads the
//! compiler and decides no resolution. The resolver's other modules and the readers in
//! [`detect`](crate::detect) import from here, while nothing here imports them.
//!
//! The recognizers of CGP's items are in crates of their own, under `crates/rustc/`. See
//! `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/recognizers.md` for what counts as
//! such an item, and
//! `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/expression-typer.md` for the
//! reading of an expression's type.

mod check_impl;
mod impl_delegate_type;
mod import_path;
mod namespace_delegate;
mod trait_items_named;
mod traits_with_method;
mod wiring_entries;

pub use check_impl::*;
pub use impl_delegate_type::*;
pub use import_path::*;
pub use namespace_delegate::*;
pub use trait_items_named::*;
pub use traits_with_method::*;
pub use wiring_entries::*;
