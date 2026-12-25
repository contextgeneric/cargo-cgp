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
mod bound;
mod byte_range;
mod call_fixed_arguments;
mod calls_at;
mod cgp_item;
mod cgp_macro_span;
mod check_impl;
mod context_param;
mod definition_span;
mod enclosing_trait_impl;
mod expr_ty;
mod fact_types;
mod holds;
mod impl_bounds;
mod impl_delegate_type;
mod impl_header;
mod impl_match;
mod impls_declaring_param_at;
mod import_path;
mod item_name;
mod keys;
mod local_body_exprs;
mod local_trait_impls;
mod lower;
mod misdirected;
mod namespace_delegate;
mod owner_has_impl_of;
mod param;
mod projected_type;
mod projection_mismatch;
mod source_text;
mod tcx;
mod trait_items_named;
mod trait_params;
mod traits_with_method;
mod unify_call_inputs;
mod unknowns;
mod wiring_entries;
mod written_order;

pub use argument_ty::*;
pub use binding::*;
pub use body_calls::*;
pub use bound::*;
pub use byte_range::*;
pub use call_fixed_arguments::*;
pub use calls_at::*;
pub use cgp_item::*;
pub use cgp_macro_span::*;
pub use check_impl::*;
pub use context_param::*;
pub use definition_span::*;
pub use enclosing_trait_impl::*;
pub use expr_ty::*;
pub use fact_types::*;
pub use holds::*;
pub use impl_bounds::*;
pub use impl_delegate_type::*;
pub use impl_header::*;
pub use impl_match::*;
pub use impls_declaring_param_at::*;
pub use import_path::*;
pub use item_name::*;
pub use keys::*;
pub use local_body_exprs::*;
pub use local_trait_impls::*;
pub use lower::*;
pub use misdirected::*;
pub use namespace_delegate::*;
pub use owner_has_impl_of::*;
pub use param::*;
pub use projected_type::*;
pub use projection_mismatch::*;
pub use source_text::*;
pub use tcx::*;
pub use trait_items_named::*;
pub use trait_params::*;
pub use traits_with_method::*;
pub use unify_call_inputs::*;
pub use unknowns::*;
pub use wiring_entries::*;
pub use written_order::*;
