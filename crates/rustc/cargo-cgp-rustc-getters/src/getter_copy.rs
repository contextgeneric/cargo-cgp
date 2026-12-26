//! Reading from the compiler what the decision on a getter's owned return asks.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/getters.md`.

use cargo_cgp_facts::{HasDefIdType, HasSpanType, HasTyType};
use cargo_cgp_getters::{
    CopiedReturn, CopiedReturnLister, CopiedReturnListerComponent, CopyChecker,
    CopyCheckerComponent, HasCopiedReturnType, HasMethodParamType, MethodParam, MethodParamLister,
    MethodParamListerComponent,
};
use cargo_cgp_item_names::{CGP_FIELD_CRATE, COPY_VALUE_FN};
use cargo_cgp_rustc_bodies::local_body_exprs;
use cargo_cgp_rustc_components::{consumer_of_provider, is_provider_trait};
use cargo_cgp_rustc_handle::{HasTcx, RustcFactTypes, is_cgp_item};
use cargo_cgp_rustc_solver::holds;
use cgp::prelude::*;
use rustc_hir::def::{DefKind, Res};
use rustc_hir::{Expr, ExprKind, QPath};
use rustc_middle::ty::{self, Ty, TyCtxt, TypeVisitableExt as _, Upcast as _};
use rustc_span::Span;
use rustc_span::def_id::DefId;

use crate::written_type::written_on_self;

/// Finds the calls of `copy_value` in the HIR. The macro writes its calls with the attribute's
/// span, so a caret on the attribute comes from the same expansion as the calls.
#[cgp_impl(new ReadCopyCallsFromHir)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasSpanType.{Span = Span},
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasCopiedReturnType.{open CopiedReturn},
)]
impl<'tcx> CopiedReturnLister {
    fn copied_returns_at(&self, caret: Span) -> Vec<CopiedReturn> {
        if !caret.from_expansion() {
            return Vec::new();
        }
        let tcx = self.tcx();
        let callsite = caret.source_callsite();
        local_body_exprs(tcx)
            .filter(|expr| {
                expr.span.from_expansion()
                    && expr.span.source_callsite() == callsite
                    && is_copy_value_call(tcx, expr)
            })
            .filter_map(|expr| copied_return(tcx, expr))
            .collect()
    }
}

/// Whether `expr` is a call of `cgp-field`'s `copy_value` by its path.
fn is_copy_value_call(tcx: TyCtxt<'_>, expr: &Expr<'_>) -> bool {
    let ExprKind::Call(callee, _) = expr.kind else {
        return false;
    };
    let ExprKind::Path(QPath::Resolved(_, path)) = callee.kind else {
        return false;
    };
    matches!(path.res, Res::Def(DefKind::Fn, callee_did)
        if is_cgp_item(tcx, callee_did, COPY_VALUE_FN, CGP_FIELD_CRATE))
}

/// The method that the body around `call` implements, or `None` when it is another body, such as
/// the default that a trait gives. A method of a provider trait counts as the consumer trait's.
fn copied_return<'tcx>(
    tcx: TyCtxt<'tcx>,
    call: &Expr<'_>,
) -> Option<CopiedReturn<RustcFactTypes<'tcx>>> {
    let owner = tcx.hir_enclosing_body_owner(call.hir_id).to_def_id();
    let implemented = tcx.opt_associated_item(owner)?.trait_item_def_id()?;
    let method = consumer_method(tcx, implemented).unwrap_or(implemented);
    let return_ty = tcx
        .fn_sig(method)
        .instantiate_identity()
        .skip_norm_wip()
        .output()
        .skip_binder();
    Some(CopiedReturn::<RustcFactTypes<'tcx>> {
        method,
        return_ty: (!return_ty.has_escaping_bound_vars()).then_some(return_ty),
    })
}

/// The method of the consumer trait that `method` of a provider trait stands for, or `None` when it
/// is a method of another trait. The two have one name.
fn consumer_method(tcx: TyCtxt<'_>, method: DefId) -> Option<DefId> {
    let trait_did = tcx.parent(method);
    if !is_provider_trait(tcx, trait_did) {
        return None;
    }
    let consumer = consumer_of_provider(tcx, trait_did, None)?;
    tcx.associated_items(consumer)
        .filter_by_name_unhygienic(tcx.item_name(method))
        .find(|item| item.is_fn())
        .map(|item| item.def_id)
}

/// Reads the parameters off the method's signature.
#[cgp_impl(new ReadParamsOfSignature)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasMethodParamType.{open MethodParam},
)]
impl<'tcx> MethodParamLister {
    fn method_params(&self, method: DefId) -> Vec<MethodParam> {
        let tcx = self.tcx();
        let sig = tcx.fn_sig(method).instantiate_identity().skip_norm_wip();
        let inputs = tcx.instantiate_bound_regions_with_erased(sig).inputs();
        let names = tcx.fn_arg_idents(method).iter();
        names
            .zip(inputs)
            .map(|(name, &ty)| MethodParam {
                name: name.map_or_else(|| "_".to_owned(), |name| name.to_string()),
                ty: written_on_self(tcx, ty),
                is_mut_ref: matches!(ty.kind(), ty::Ref(_, _, mutability) if mutability.is_mut()),
            })
            .collect()
    }
}

/// Asks the trait solver for the lang item `Copy`. Without that item, nothing is told apart, so
/// every type counts as `Copy`.
#[cgp_impl(new AskSolverForCopy)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> CopyChecker {
    fn is_copy(&self, ty: Ty) -> bool {
        let tcx = self.tcx();
        tcx.lang_items().copy_trait().is_none_or(|copy| {
            let bound = ty::TraitRef::new(tcx, copy, [ty]);
            holds(tcx, ty::Binder::dummy(bound).upcast(tcx))
        })
    }
}
