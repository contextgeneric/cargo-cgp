//! Deciding why a field that is required is not there.

use cargo_cgp_facts::{CanPrintTy, HasTyType};
use cgp::prelude::*;

use crate::{CanFindDeclaredField, CanReadDerefTarget, FieldIssue};

/// How many `Deref` targets the search for a field follows, so that two types that each dereference
/// to the other cannot make it loop.
const MAX_DEREF: u32 = 16;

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
#[uses(CanFindDeclaredField, CanReadDerefTarget, CanPrintTy)]
#[use_type(HasTyType.Ty)]
pub fn field_issue(&self, owner: Ty, name: &str) -> FieldIssue {
    if self.declares_field(owner, name) {
        return FieldIssue::Present;
    }
    let mut current = owner;
    for _ in 0..MAX_DEREF {
        let Some(target) = self.deref_target(current) else {
            break;
        };
        if self.declares_field(target, name) {
            return FieldIssue::PresentViaDeref {
                target: self.print_ty(target),
            };
        }
        current = target;
    }
    FieldIssue::Missing
}
