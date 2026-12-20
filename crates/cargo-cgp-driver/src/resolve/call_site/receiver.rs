//! Reading the context type off the call's receiver expression.

use rustc_hir::Expr;
use rustc_middle::ty::{Ty, TyCtxt};
use rustc_span::Span;

use crate::resolve::query::{ExprTyper, local_body_exprs};

/// The context type a call's receiver expression names: the *receiver* carries the context in a
/// consumer-method call, so this is the anchor's one source of it. The type is read syntactically,
/// by [`ExprTyper`] under its receiver reading: a path to a binding follows the binding (a `let`
/// typed by its annotation or its initializer, a fn parameter typed by the enclosing signature); a
/// struct literal, unit-struct value, const, or static names its type directly; a call to a
/// non-generic fn, or to a non-generic tuple-struct or variant constructor such as
/// `Shape::Circle(…)`, takes the callee's declared return type; references are peeled on the way.
/// `None` for a receiver whose type only typeck could know (a method call's result, a field
/// access), and for a type-relative call such as `MyApp::new()`.
pub fn receiver_context<'tcx>(tcx: TyCtxt<'tcx>, expr: &Expr<'tcx>) -> Option<Ty<'tcx>> {
    ExprTyper::receiver(tcx).ty(expr)
}

/// The context types recovered from the *expressions* at the diagnostic's spans, by reading each
/// overlapping expression's type syntactically ([`receiver_context`]). This reaches a use-site
/// failure whose context is *not* on any struct-definition span but is the **value whose type
/// fails**: the argument of a call bounded on a trait (`greet_all(app)`), where the context
/// comes from `app`'s binding rather than from a span on `App`'s definition (rustc puts its "not
/// implemented for `App`" span on the `#[derive(HasField)]` attribute, outside the struct item).
/// Every kind of expression `receiver_context` understands contributes; the caller filters to local
/// ADTs and gates each on actually failing the trait, so an unrelated overlapping expression
/// (the enclosing call, whose "context" would be its return type) contributes nothing.
pub fn contexts_at_spans<'tcx>(tcx: TyCtxt<'tcx>, spans: &[Span]) -> Vec<Ty<'tcx>> {
    local_body_exprs(tcx)
        .filter(|expr| spans.iter().any(|span| span.overlaps(expr.span)))
        .filter_map(|expr| receiver_context(tcx, expr))
        .collect()
}
