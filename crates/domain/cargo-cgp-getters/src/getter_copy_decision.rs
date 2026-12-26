//! Deciding which getters return an owned value that is not `Copy` (`[CGP-E071]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/getters.md`.

use cargo_cgp_facts::{
    CanNameItem, CanReadBorrowShape, CanRecognizeParam, CanRenderTy, HasDefIdType, HasSpanType,
    HasTyType,
};
use cgp::prelude::*;

use crate::{
    CanCheckCopy, CanListCopiedReturns, CanListMethodParams, CopiedReturn, GetterParam,
    GetterReturnsNonCopy, HasCopiedReturnType, HasMethodParamType, MethodParam, OwnedGetter,
};

/// The getters behind the macro call at `caret` whose owned returns are not `Copy`, or `None` when
/// there is none and the error has another cause.
///
/// A getter whose return type holds a generic parameter or a lifetime of the method is left out,
/// since only a use of it settles whether the type is `Copy`. The getters stand in the order of
/// [`copied_returns_at`](CanListCopiedReturns::copied_returns_at), and of two with one name, the
/// first counts alone.
#[cgp_fn]
#[uses(
    CanListCopiedReturns,
    CanListMethodParams,
    CanRecognizeParam,
    CanCheckCopy,
    CanNameItem,
    CanRenderTy,
    CanReadBorrowShape
)]
#[use_type(
    HasSpanType.Span,
    HasDefIdType.DefId,
    HasTyType.Ty,
    HasCopiedReturnType.{open CopiedReturn},
    HasMethodParamType.{open MethodParam},
)]
pub fn classify_getter_returns_non_copy(&self, caret: Span) -> Option<GetterReturnsNonCopy> {
    let copied: Vec<CopiedReturn> = self.copied_returns_at(caret);
    let mut getters: Vec<OwnedGetter> = Vec::new();
    for CopiedReturn { method, return_ty } in copied {
        let Some(return_ty) = return_ty else {
            continue;
        };
        if self.holds_param(return_ty) || self.is_copy(return_ty) {
            continue;
        }
        let name = self.item_name(method);
        if getters.iter().any(|getter| getter.method == name) {
            continue;
        }
        let params: Vec<MethodParam> = self.method_params(method);
        let params = params.into_iter().map(|param| GetterParam {
            name: param.name,
            ty: self.render_ty(param.ty),
            is_mut_ref: param.is_mut_ref,
        });
        getters.push(OwnedGetter {
            method: name,
            params: params.collect(),
            return_ty: self.render_ty(return_ty),
            borrow: self.borrow_shape(return_ty),
        });
    }
    (!getters.is_empty()).then_some(GetterReturnsNonCopy { getters })
}
