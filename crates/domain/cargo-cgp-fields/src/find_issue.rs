//! Deciding why a field that is required is not there.

use cargo_cgp_facts::{CanPrintTy, HasTyType};
use cgp::prelude::*;

use crate::{CanFindDeclaredField, CanReadDerefTarget, FieldIssue};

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
/// Postcondition:
///
/// - [`Present`](FieldIssue::Present) exactly when `owner` declares the field itself;
/// - otherwise [`PresentViaDeref`](FieldIssue::PresentViaDeref) with the first type that declares
///   it, among those that `owner` reaches by dereferencing up to 16 times;
/// - otherwise [`Missing`](FieldIssue::Missing).
///
/// Precondition: that of [`CanPrintTy`].
#[cgp_fn(CanFindFieldIssue)]
#[uses(CanFindDeclaredField, CanListDerefChain, CanPrintTy)]
#[use_type(HasTyType.Ty)]
pub fn field_issue(&self, owner: Ty, name: &str) -> FieldIssue {
    let chain = self.deref_chain(owner);
    match chain.iter().position(|ty| self.declares_field(*ty, name)) {
        Some(0) => FieldIssue::Present,
        Some(at) => FieldIssue::PresentViaDeref {
            target: self.print_ty(chain[at]),
        },
        None => FieldIssue::Missing,
    }
}
