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
extern crate rustc_trait_selection;

mod argument_ty;
mod binding;
mod call_fixed_arguments;
mod expr_ty;
mod lower;
mod unify_call_inputs;

pub use argument_ty::argument_ty;
pub use binding::{
    binding_let_annotation, declared_binding_ty, local_binding, param_declared_input,
    param_declared_input_binder,
};
pub use call_fixed_arguments::call_fixed_arguments;
pub use expr_ty::ExprTyper;
pub use lower::{WrittenArg, lower_hir_ty, peel_hir_refs, written_args};
pub use unify_call_inputs::unify_call_inputs;
