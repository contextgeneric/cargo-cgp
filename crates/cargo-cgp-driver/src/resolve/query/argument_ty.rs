//! Reading an argument's type through the enclosing function's signature.

use rustc_hir::Expr;
use rustc_infer::infer::{BoundRegionConversionTime, InferCtxt};
use rustc_middle::ty::Ty;
use rustc_span::DUMMY_SP;

use crate::resolve::query::{ExprTyper, local_binding, param_declared_input_binder};

/// The type an argument expression has without typeck: the type [`ExprTyper`] reads, or, for a path
/// to a fn parameter whose written type the typer does not lower, such as a type parameter, the
/// parameter's input in the enclosing function's signature.
pub fn argument_ty<'tcx>(infcx: &InferCtxt<'tcx>, arg: &Expr<'tcx>) -> Option<Ty<'tcx>> {
    if let Some(ty) = ExprTyper::new(infcx).ty(arg) {
        return Some(ty);
    }
    let binding = local_binding(arg)?;
    // A parameter's late-bound lifetimes (`shape: &Shape`) become fresh region variables, as they
    // would at a call, so the type unifies with a declared input.
    param_declared_input_binder(infcx.tcx, binding).map(|declared| {
        infcx.instantiate_binder_with_fresh_vars(
            DUMMY_SP,
            BoundRegionConversionTime::FnCall,
            declared,
        )
    })
}
