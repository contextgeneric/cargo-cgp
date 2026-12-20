//! Reading the type an argument expression writes syntactically.

use rustc_hir::Expr;
use rustc_infer::infer::InferCtxt;
use rustc_middle::ty::Ty;

use crate::resolve::query::ExprTyper;

/// The type an argument expression *writes*, syntactically: the call-side information the
/// signature unification consumes, read by [`ExprTyper`] under its written reading. Covered shapes:
/// a unit-struct or unit-variant value path with its written arguments (`PhantomData::<Program>`,
/// `GetMethod`), a non-generic const, a struct literal, a reference, a tuple (its *structure*
/// recovered even when some elements are not written), a literal whose type is definite (`"…"`,
/// suffixed numerics, `true`, `'c'`), and a call to a non-generic fn (its declared return type).
/// `None` for anything whose type only inference could know (an unsuffixed literal, a variable, a
/// generic constructor like `Vec::new()`), leaving the corresponding parameter unknown rather than
/// guessed.
pub fn expr_written_ty<'tcx>(infcx: &InferCtxt<'tcx>, expr: &Expr<'tcx>) -> Option<Ty<'tcx>> {
    ExprTyper::written(infcx).ty(expr)
}
