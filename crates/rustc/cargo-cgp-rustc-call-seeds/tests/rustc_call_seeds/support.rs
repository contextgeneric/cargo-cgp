//! The method calls of a program that need not type-check.

use cargo_cgp_rustc_bodies::local_body_exprs;
use cargo_cgp_rustc_testing::with_expanded_tcx;
use rustc_hir::{Expr, ExprKind, QPath};
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_middle::ty::{Ty, TyCtxt};
use rustc_span::Span;

/// Resolve the names of `items`, and run `check` with the program.
pub fn with_program(items: &str, check: impl for<'tcx> FnOnce(TyCtxt<'tcx>) + Send) {
    with_expanded_tcx(items, check);
}

/// The receiver and the arguments of the one call of the method `name`.
pub fn call_of<'tcx>(tcx: TyCtxt<'tcx>, name: &str) -> (&'tcx Expr<'tcx>, &'tcx [Expr<'tcx>]) {
    let mut calls = local_body_exprs(tcx).filter_map(|expr| match expr.kind {
        ExprKind::MethodCall(method, receiver, args, _) if method.ident.as_str() == name => {
            Some((receiver, args))
        }
        _ => None,
    });
    let call = calls.next().unwrap_or_else(|| panic!("a call of `{name}`"));
    assert!(calls.next().is_none(), "one call of `{name}`");
    call
}

/// The place of the one argument in the call of the function `name`.
pub fn argument_of(tcx: TyCtxt<'_>, name: &str) -> Span {
    let found = local_body_exprs(tcx).find_map(|expr| match expr.kind {
        ExprKind::Call(callee, [arg])
            if matches!(
                callee.kind,
                ExprKind::Path(QPath::Resolved(None, path))
                    if path.segments.last().is_some_and(|last| last.ident.as_str() == name)
            ) =>
        {
            Some(arg.span)
        }
        _ => None,
    });
    found.unwrap_or_else(|| panic!("a call of `{name}`"))
}

/// The type `ty`, with each type in it by its own name.
pub fn shown(ty: Ty<'_>) -> String {
    with_forced_trimmed_paths!(ty.to_string())
}
