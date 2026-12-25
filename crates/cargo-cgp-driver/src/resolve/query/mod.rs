//! The compiler readers and solver helpers more than one stage uses. Every module here reads the
//! compiler and decides no resolution. The resolver's other modules and the readers in
//! [`detect`](crate::detect) import from here, while nothing here imports them.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/recognizers.md` for what
//! counts as an item of CGP, and
//! `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/expression-typer.md` for the
//! reading of an expression's type.

mod argument_ty;
mod binding;
mod body_calls;
mod call_fixed_arguments;
mod calls_at;
mod cgp_item;
mod cgp_macro_span;
mod check_impl;
mod context_param;
mod expr_ty;
mod holds;
mod impl_delegate_type;
mod impl_match;
mod import_path;
mod keys;
mod local_body_exprs;
mod lower;
mod misdirected;
mod namespace_delegate;
mod projected_type;
mod projection_mismatch;
mod trait_items_named;
mod traits_with_method;
mod unify_call_inputs;
mod unknowns;
mod wiring_entries;
mod written_order;

pub use argument_ty::*;
pub use binding::*;
pub use body_calls::*;
pub use call_fixed_arguments::*;
pub use calls_at::*;
pub use cgp_item::*;
pub use cgp_macro_span::*;
pub use check_impl::*;
pub use context_param::*;
pub use expr_ty::*;
pub use holds::*;
pub use impl_delegate_type::*;
pub use impl_match::*;
pub use import_path::*;
pub use keys::*;
pub use local_body_exprs::*;
pub use lower::*;
pub use misdirected::*;
pub use namespace_delegate::*;
pub use projected_type::*;
pub use projection_mismatch::*;
pub use trait_items_named::*;
pub use traits_with_method::*;
pub use unify_call_inputs::*;
pub use unknowns::*;
pub use wiring_entries::*;
pub use written_order::*;
