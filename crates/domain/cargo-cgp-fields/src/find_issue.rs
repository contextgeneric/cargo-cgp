//! Deciding why a field that is required is not there.

use cargo_cgp_facts::{CanPrintTy, CanRecognizeLocalType, HasTyType};
use cgp::prelude::*;

use crate::{CanFindDeclaredField, CanReadDerefTarget, CanRecognizeNamedFields, FieldIssue};

/// How many `Deref` targets the search for a field follows, so that two types that each dereference
/// to the other cannot make it loop.
const MAX_DEREF: usize = 16;

/// `owner`, and then each type that it reaches by dereferencing up to 16 times, in that order.
#[cgp_fn(CanListDerefChain)]
#[uses(CanReadDerefTarget)]
#[use_type(HasTyType.Ty)]
pub fn deref_chain(&self, owner: Ty) -> Vec<Ty> {
    let next = |ty: &Ty| self.deref_target(*ty);
    let chain = std::iter::successors(Some(owner), next);
    chain.take(1 + MAX_DEREF).collect()
}

/// Why `owner` does not give the field `name` through `HasField`.
///
/// Postcondition: the holder is the first type that declares the field, among `owner` and those
/// that it reaches by dereferencing up to 16 times, or `owner` where none does. The issue is
///
/// - [`Foreign`](FieldIssue::Foreign) exactly when the holder is a struct with named fields that
///   another crate defines;
/// - otherwise [`Missing`](FieldIssue::Missing) when no type declares the field;
/// - otherwise [`Present`](FieldIssue::Present) when the holder is `owner`, and
///   [`PresentViaDeref`](FieldIssue::PresentViaDeref) when it is another type.
///
/// Precondition: that of [`CanPrintTy`].
#[cgp_fn(CanFindFieldIssue)]
#[uses(
    CanFindDeclaredField,
    CanListDerefChain,
    CanRecognizeNamedFields,
    CanRecognizeLocalType,
    CanPrintTy
)]
#[use_type(HasTyType.Ty)]
pub fn field_issue(&self, owner: Ty, name: &str) -> FieldIssue {
    let chain = self.deref_chain(owner);
    let declaring = chain.iter().position(|ty| self.declares_field(*ty, name));
    let holder = chain[declaring.unwrap_or(0)];
    if self.has_named_fields(holder) && !self.is_local_type(holder) {
        return FieldIssue::Foreign {
            holder: self.print_ty(holder),
        };
    }
    match declaring {
        Some(0) => FieldIssue::Present,
        Some(_) => FieldIssue::PresentViaDeref {
            target: self.print_ty(holder),
        },
        None => FieldIssue::Missing,
    }
}
