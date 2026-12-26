//! The uses of a function whose name sits at a diagnostic's span.

use rustc_hir::{self as hir, Expr, ExprKind, HirId, Node, PathSegment, QPath};
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;

use crate::local_body_exprs;

/// A use of a function whose name overlaps a span.
pub enum CallAt<'tcx> {
    /// A method call, `receiver.method(args)`.
    Method {
        /// The call expression.
        hir_id: HirId,
        /// The method's segment.
        segment: &'tcx PathSegment<'tcx>,
    },
    /// A type-relative path, `Type::function`, called or not.
    TypeRelative {
        /// The call expression, `Type::function(args)`, or the path itself where nothing calls it,
        /// as in `map(Type::function)`.
        hir_id: HirId,
        /// The qualifying type as written.
        qself: &'tcx hir::Ty<'tcx>,
        /// The function's segment.
        segment: &'tcx PathSegment<'tcx>,
    },
}

/// Every method call and every type-relative path in the local crate's bodies whose method or
/// function segment overlaps `span`, in the order of [`local_body_exprs`](fn@local_body_exprs). A
/// path that is called is listed once, as its call. A path can also name a constant, which reads as
/// a function that nothing calls.
///
/// Matching the segment's own span keeps out a call nested beside the failing one in the same
/// expression (a sibling argument of one `format!`, say). A caller that needs one call keeps the
/// kinds it accepts and takes the last.
pub fn calls_at<'tcx>(tcx: TyCtxt<'tcx>, span: Span) -> impl Iterator<Item = CallAt<'tcx>> {
    local_body_exprs(tcx).filter_map(move |expr| match expr.kind {
        ExprKind::MethodCall(segment, ..) if segment.ident.span.overlaps(span) => {
            Some(CallAt::Method {
                hir_id: expr.hir_id,
                segment,
            })
        }
        // A path that is called comes a second time as the callee, and is left out there.
        ExprKind::Call(callee, _) => type_relative(expr.hir_id, callee, span),
        _ if is_callee(tcx, expr) => None,
        _ => type_relative(expr.hir_id, expr, span),
    })
}

/// The use `hir_id` of the function that `path` names, when it is a type-relative path whose last
/// segment overlaps `span`.
fn type_relative<'tcx>(hir_id: HirId, path: &'tcx Expr<'tcx>, span: Span) -> Option<CallAt<'tcx>> {
    match path.kind {
        ExprKind::Path(QPath::TypeRelative(qself, segment))
            if segment.ident.span.overlaps(span) =>
        {
            Some(CallAt::TypeRelative {
                hir_id,
                qself,
                segment,
            })
        }
        _ => None,
    }
}

/// Whether `expr` is what a call calls, rather than one of its arguments.
fn is_callee<'tcx>(tcx: TyCtxt<'tcx>, expr: &Expr<'tcx>) -> bool {
    matches!(
        tcx.parent_hir_node(expr.hir_id),
        Node::Expr(Expr { kind: ExprKind::Call(callee, _), .. }) if callee.hir_id == expr.hir_id
    )
}
