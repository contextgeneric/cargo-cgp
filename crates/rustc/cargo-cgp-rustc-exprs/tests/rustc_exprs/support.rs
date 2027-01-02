//! The expressions and the calls of a program, for the tests that read a type of one.

use cargo_cgp_rustc_bodies::local_body_exprs;
use rustc_hir::{Expr, ExprKind, QPath};
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_middle::ty::{Ty, TyCtxt};

/// The arguments of the one call by the name `function` in the program, a method's receiver left
/// out.
pub fn arguments_of<'tcx>(tcx: TyCtxt<'tcx>, function: &str) -> &'tcx [Expr<'tcx>] {
    let mut calls = local_body_exprs(tcx).filter_map(|expr| match expr.kind {
        ExprKind::MethodCall(method, _, arguments, _) if method.ident.as_str() == function => {
            Some(arguments)
        }
        ExprKind::Call(callee, arguments)
            if matches!(
                callee.kind,
                ExprKind::Path(QPath::Resolved(None, path))
                    if path.segments.last().is_some_and(|last| last.ident.as_str() == function)
            ) =>
        {
            Some(arguments)
        }
        _ => None,
    });
    let arguments = calls
        .next()
        .unwrap_or_else(|| panic!("a call of `{function}`"));
    assert!(calls.next().is_none(), "one call of `{function}`");
    arguments
}

/// The type `ty` with each type in it by its own name.
pub fn shown(ty: Ty<'_>) -> String {
    with_forced_trimmed_paths!(ty.to_string())
}
