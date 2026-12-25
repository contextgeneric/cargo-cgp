//! The method calls that a diagnostic is about.

use cargo_cgp_caret::Operand;
use cargo_cgp_rustc_bodies::local_body_exprs;
use cargo_cgp_rustc_handle::byte_range;
use rustc_hir::{Expr, ExprKind, HirId};
use rustc_middle::ty::TyCtxt;
use rustc_span::{Span, Symbol};

/// One method call found at the diagnostic's primary spans: the method name, the receiver
/// expression, the call's argument expressions, and the call expression's id, for which the
/// compiler records the traits in scope.
pub struct MethodCall<'tcx> {
    /// The method's name as written.
    pub method: Symbol,
    /// The receiver expression.
    pub receiver: &'tcx Expr<'tcx>,
    /// The argument expressions, without the receiver.
    pub args: &'tcx [Expr<'tcx>],
    /// The call expression's id, for which the compiler records the traits in scope.
    pub hir_id: HirId,
}

/// Every method-call expression in a local body that one of the diagnostic's primary spans is
/// about. A use-site failure's primary span sits on the method name, on one whole argument, or on
/// the whole call (rustc's re-report where the result is awaited included), so a call is collected
/// when a span overlaps it without lying strictly inside its receiver or one of its arguments. An
/// error inside an argument (an `Rc` passed to a `Send` bound in `person.greet(count(Rc::new(1)))`)
/// is about that argument's own code, and an error elsewhere in the enclosing body is about no
/// call. A call comes before the calls inside it.
pub fn method_calls_at<'tcx>(tcx: TyCtxt<'tcx>, spans: &[Span]) -> Vec<MethodCall<'tcx>> {
    local_body_exprs(tcx)
        .filter_map(|expr| {
            if let ExprKind::MethodCall(segment, receiver, args, _) = expr.kind
                && spans.iter().any(|&span| {
                    is_about_call(span, expr.span, std::iter::once(receiver).chain(args))
                })
            {
                Some(MethodCall {
                    method: segment.ident.name,
                    receiver,
                    args,
                    hir_id: expr.hir_id,
                })
            } else {
                None
            }
        })
        .collect()
}

/// Whether a diagnostic's primary `span` is about the call spanning `call`: it overlaps the call
/// and does not lie strictly inside one of its `operands` (a method call's receiver and arguments,
/// or a path call's arguments). A span equal to a whole argument (the `PhantomData` tag a failing
/// handler call is reported on) is about the call.
pub fn is_about_call<'a, 'tcx: 'a>(
    span: Span,
    call: Span,
    operands: impl IntoIterator<Item = &'a Expr<'tcx>>,
) -> bool {
    cargo_cgp_caret::is_about_call(
        byte_range(span),
        byte_range(call),
        operands.into_iter().map(|operand| Operand {
            range: byte_range(operand.span),
            is_caret: operand.span == span,
        }),
    )
}
