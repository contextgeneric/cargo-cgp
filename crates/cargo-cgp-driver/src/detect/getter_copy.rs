//! Detecting a getter trait whose owned return is not `Copy` (`[CGP-E071]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/driver/diagnostic-reshapes.md`.

use cargo_cgp_error_processing::{GetterReturnsNonCopy, OwnedGetter};
use rustc_hir::def::{DefKind, Res};
use rustc_hir::{ExprKind, QPath};
use rustc_middle::ty::{self, TyCtxt, TypeVisitableExt, Upcast as _};
use rustc_span::Span;

use crate::config::{CGP_FIELD_CRATE, COPY_VALUE_FN};
use crate::resolve::classify::borrow_shape;
use crate::resolve::label::render_ty;
use crate::resolve::query::{holds, is_cgp_item, local_body_exprs};

/// Recognize the `E0277` that a getter macro's `copy_value` call raises for an owned return that is
/// not `Copy`, and recover the getters, or `None` for any other diagnostic. The macro writes its
/// calls with the attribute's span, so `primary_span`, the caret on the attribute, comes from the
/// same expansion as the calls.
///
/// Postcondition: `Some` only when `primary_span` comes from a macro expansion, and a local call of
/// `cgp-field`'s `copy_value` from that expansion sits in a method of a trait impl. Each such
/// method whose trait method returns a type without generic parameters that is not `Copy` is one
/// getter, and at least one is found.
pub fn detect_getter_returns_non_copy(
    tcx: TyCtxt<'_>,
    primary_span: Span,
) -> Option<GetterReturnsNonCopy> {
    if !primary_span.from_expansion() {
        return None;
    }
    let callsite = primary_span.source_callsite();
    let copy = tcx.lang_items().copy_trait()?;
    let mut getters: Vec<OwnedGetter> = Vec::new();
    for expr in local_body_exprs(tcx) {
        let ExprKind::Call(callee, _) = expr.kind else {
            continue;
        };
        let ExprKind::Path(QPath::Resolved(_, path)) = callee.kind else {
            continue;
        };
        let Res::Def(DefKind::Fn, callee_did) = path.res else {
            continue;
        };
        if !is_cgp_item(tcx, callee_did, COPY_VALUE_FN, CGP_FIELD_CRATE)
            || !expr.span.from_expansion()
            || expr.span.source_callsite() != callsite
        {
            continue;
        }
        let method = tcx.hir_enclosing_body_owner(expr.hir_id).to_def_id();
        let Some(trait_method) = tcx
            .opt_associated_item(method)
            .and_then(|item| item.trait_item_def_id())
        else {
            continue;
        };
        let return_ty = tcx
            .fn_sig(trait_method)
            .instantiate_identity()
            .skip_norm_wip()
            .output()
            .skip_binder();
        if return_ty.has_param()
            || return_ty.has_escaping_bound_vars()
            || holds(
                tcx,
                ty::Binder::dummy(ty::TraitRef::new(tcx, copy, [return_ty])).upcast(tcx),
            )
        {
            continue;
        }
        let name = tcx.item_name(trait_method).to_string();
        if getters.iter().any(|getter| getter.method == name) {
            continue;
        }
        getters.push(OwnedGetter {
            method: name,
            return_ty: render_ty(tcx, return_ty),
            borrow: borrow_shape(tcx, return_ty),
        });
    }
    (!getters.is_empty()).then_some(GetterReturnsNonCopy { getters })
}
