//! Deciding which getters return an owned value that is not `Copy` (`[CGP-E071]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/getters.md`.

use cargo_cgp_facts::{
    CanNameItem, CanReadBorrowShape, CanRenderTy, HasDefIdType, HasSpanType, HasTyType,
};
use cgp::prelude::*;

use crate::{
    CanCheckReturnCopy, CanListCopiedReturns, CanListMethodParams, CopiedReturn, CopyAnswer,
    CopyBound, GetterParam, GetterReturnsNonCopy, HasCopiedReturnType, HasMethodParamType,
    MethodParam, MissingCopy, OwnedGetter,
};

/// The getters behind the macro call at `caret` whose owned returns are not `Copy`, or are so only
/// with a bound that the trait does not declare. `None` when there is none and the error has
/// another cause.
///
/// A getter whose return type holds a lifetime of the method is left out. The getters stand in the
/// order of [`copied_returns_at`](CanListCopiedReturns::copied_returns_at), and of two with one
/// name, the first counts alone.
#[cgp_fn]
#[uses(
    CanListCopiedReturns,
    CanListMethodParams,
    CanCheckReturnCopy,
    CanNameItem,
    CanRenderTy,
    CanReadBorrowShape
)]
#[use_type(
    HasSpanType.Span,
    HasDefIdType.DefId,
    HasTyType.Ty,
    HasCopiedReturnType.{open CopiedReturn, open CopyAnswer, open MissingCopy},
    HasMethodParamType.{open MethodParam},
)]
pub fn classify_getter_returns_non_copy(&self, caret: Span) -> Option<GetterReturnsNonCopy> {
    let copied: Vec<CopiedReturn> = self.copied_returns_at(caret);
    let mut getters: Vec<OwnedGetter> = Vec::new();
    for copied in copied {
        let Some(return_ty) = copied.return_ty else {
            continue;
        };
        let missing: Vec<MissingCopy> = match self.return_copy(copied) {
            CopyAnswer::Copies => continue,
            CopyAnswer::WithBounds(missing) => missing,
            CopyAnswer::Never => Vec::new(),
        };
        let name = self.item_name(copied.method);
        if getters.iter().any(|getter| getter.method == name) {
            continue;
        }
        let params: Vec<MethodParam> = self.method_params(copied.method);
        let params = params.into_iter().map(|param| GetterParam {
            name: param.name,
            ty: self.render_ty(param.ty),
            is_mut_ref: param.is_mut_ref,
        });
        let bounds = missing.into_iter().map(|bound| match bound {
            MissingCopy::Of(ty) => CopyBound::Of(self.render_ty(ty)),
            MissingCopy::OwnType(item) => CopyBound::OwnType(self.item_name(item)),
        });
        getters.push(OwnedGetter {
            method: name,
            params: params.collect(),
            return_ty: self.render_ty(return_ty),
            borrow: self.borrow_shape(return_ty),
            missing_bounds: bounds.collect(),
        });
    }
    (!getters.is_empty()).then_some(GetterReturnsNonCopy { getters })
}
