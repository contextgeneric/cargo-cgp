//! Naming the cause that a requirement on a field is.

use cargo_cgp_facts::{
    CanDecodeSymbol, CanFindOwnerImpl, CanFindSimilarField, CanNameMember, CanPrintTy,
    CanReadFieldBound, FieldBound, HasFieldBoundType, HasProjectionMismatchType, HasTraitRefType,
    ProjectionMismatch,
};
use cgp::prelude::*;

use crate::type_mismatch::CanNameFieldTypeMismatch;
use crate::{
    CanFindFieldIssue, CanFindFieldOwner, CanNameTupleIndex, CanReadFieldType,
    CanReadRequiredFieldType, CanRecognizeNamedFields, Field, FieldFix, FieldIssue, FieldLeaf,
};

/// The cause that the requirement `bound` on a field is, under the obligation `parent`. With a
/// `mismatch`, the type has the field, and it is of another type than the required one.
///
/// `None` when `bound` is no requirement on a field, and when the tag of the field names none. The
/// `Index` of a tuple's field names one by its position with a `mismatch` alone, since the struct
/// then has the field. Without one, a position is no name that a field could be added by.
///
/// Postcondition:
///
/// - With a `mismatch`, the cause names the type that the struct declares for the field, or `_`
///   where it declares none. On a builder, it names the struct that the builder builds.
/// - Without one, the cause has the issue of [`field_issue`]. Only a field that is missing has
///   facts for its `help`s. Adding it is confirmed to help exactly when the struct declares its
///   fields by name, and has an impl of `HasField` for another one.
///
/// Precondition: `bound` does not hold, or `mismatch` is the one on its `Value`. A field that a
/// builder does not hold yet is another cause, so a caller asks for that one first. Beside it, that
/// of [`CanPrintTy`].
///
/// [`field_issue`]: CanFindFieldIssue::field_issue
#[cgp_fn(CanNameFieldCause)]
#[uses(
    CanReadFieldBound,
    CanDecodeSymbol,
    CanNameMember,
    CanFindFieldOwner,
    CanReadFieldType,
    CanNameFieldTypeMismatch,
    CanFindFieldIssue,
    CanRecognizeNamedFields,
    CanFindOwnerImpl,
    CanReadRequiredFieldType,
    CanFindSimilarField,
    CanNameTupleIndex,
    CanPrintTy
)]
#[use_type(
    HasTraitRefType.TraitRef,
    HasFieldBoundType.{open FieldBound},
    HasProjectionMismatchType.{open ProjectionMismatch},
)]
pub fn field_cause(
    &self,
    bound: TraitRef,
    parent: Option<TraitRef>,
    mismatch: Option<&ProjectionMismatch>,
) -> Option<FieldLeaf> {
    let FieldBound {
        trait_did,
        owner,
        tag,
    } = self.field_bound(bound)?;
    if let Some(mismatch) = mismatch {
        let name = self.member_name(tag)?;
        let owner = self.field_owner(owner);
        let actual = self.field_type(owner, &name);
        return Some(FieldLeaf::FieldTypeMismatch(self.field_type_mismatch(
            owner,
            name,
            actual,
            mismatch.expected,
        )));
    }
    let name = self.decode_symbol(tag)?;
    let issue = self.field_issue(owner, &name);
    let fix = match issue {
        FieldIssue::Missing => {
            let ty = parent.and_then(|parent| self.required_field_type(parent, bound));
            FieldFix {
                // A struct without an impl for any field may lack the derive as well.
                confirmed: self.has_named_fields(owner) && self.owner_has_impl_of(trait_did, owner),
                ty: ty.map(|ty| self.print_ty(ty)),
                similar: self.similar_field(owner, &name),
                index_tag: self.tuple_index_tag(owner, &name),
            }
        }
        FieldIssue::Present | FieldIssue::PresentViaDeref { .. } => FieldFix::default(),
    };
    Some(FieldLeaf::Field(Field {
        name,
        owner: self.print_ty(owner),
        issue,
        fix,
    }))
}
