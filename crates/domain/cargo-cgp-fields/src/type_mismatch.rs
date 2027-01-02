//! Wording the two types of a field that has another type than the required one.

use cargo_cgp_facts::{
    CanPrintTy, CanResolveProjection, HasProjectionMismatchType, HasTyType, ProjectionMismatch,
};
use cgp::prelude::*;

use crate::find_issue::CanListDerefChain;
use crate::{CanFindFieldOwner, CanReadFieldType, FieldTypeMismatch};

/// The cause that the field `name`, as `context` gives it, has another type than `mismatch`
/// requires.
///
/// The compiler settles which type `context` gives. The struct that declares the field tells where
/// to change it, and writes the type as the program does. That struct can be a type that `context`
/// dereferences to, also where `context` declares a field of the name itself, which nothing reads.
///
/// Postcondition:
///
/// - The cause is on the first type that declares the field with the type that is given, among
///   `context` and what it dereferences to. A builder stands for the struct that it builds.
/// - Where none does, as for a hand-written impl of `HasField` or behind a generic impl of `Deref`,
///   it is on `context`, with the type that is given.
/// - A type that the compiler does not settle is that of the first type that declares the field, or
///   reads as `_` where none does.
/// - The required type has the type that it resolves to beside it exactly where the program settles
///   one, and that one prints otherwise.
///
/// Precondition: that of [`CanPrintTy`]. The associated type of `mismatch` is the type of the
/// field.
#[cgp_fn(CanNameFieldTypeMismatch)]
#[uses(
    CanFindFieldOwner,
    CanListDerefChain,
    CanReadFieldType,
    CanResolveProjection,
    CanPrintTy
)]
#[use_type(HasTyType.Ty, HasProjectionMismatchType.{open ProjectionMismatch})]
pub fn field_type_mismatch(
    &self,
    context: Ty,
    name: String,
    mismatch: &ProjectionMismatch,
) -> FieldTypeMismatch {
    let context = self.field_owner(context);
    let given = self.resolve_projection(mismatch.alias);
    let chain = self.deref_chain(context);
    let mut declared = chain
        .into_iter()
        .filter_map(|ty| Some((ty, self.field_type(ty, &name)?)));
    let found = match given {
        Some(given) => {
            let of_given = |&(_, ty): &(Ty, Ty)| self.resolve_projection(ty) == Some(given);
            Some(declared.find(of_given).unwrap_or((context, given)))
        }
        None => declared.next(),
    };
    let (owner, actual) = found.map_or((context, None), |(owner, ty)| (owner, Some(ty)));
    let expected = mismatch.expected;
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
