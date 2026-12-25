//! Wording the two types of a field that has another type than the required one.

use cargo_cgp_facts::{CanPrintTy, CanResolveProjection, HasTyType};
use cgp::prelude::*;

use crate::FieldTypeMismatch;

/// The cause that the field `name` of `owner` has the type `actual` where `expected` is required.
///
/// Postcondition: an `actual` that is not known reads as `_`. The required type has the type that
/// it resolves to beside it exactly where the program settles one, and that one prints otherwise.
///
/// Precondition: that of [`CanPrintTy`].
#[cgp_fn(CanNameFieldTypeMismatch)]
#[uses(CanResolveProjection, CanPrintTy)]
#[use_type(HasTyType.Ty)]
pub fn field_type_mismatch(
    &self,
    owner: Ty,
    name: String,
    actual: Option<Ty>,
    expected: Ty,
) -> FieldTypeMismatch {
    let required = self.print_ty(expected);
    // A required type can name an associated type of the context, as `Pool<<App as HasDbType>::Db>`
    // does. That form says where the requirement comes from, so it stays, and what it resolves to
    // goes beside it.
    let resolved = self.resolve_projection(expected);
    FieldTypeMismatch {
        name,
        owner: self.print_ty(owner),
        expected_normalized: resolved
            .map(|ty| self.print_ty(ty))
            .filter(|resolved| *resolved != required),
        expected: required,
        actual: actual.map_or_else(|| "_".to_owned(), |ty| self.print_ty(ty)),
    }
}
