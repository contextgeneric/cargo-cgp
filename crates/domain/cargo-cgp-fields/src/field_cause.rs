//! Naming the cause that a requirement on a field is.

use cargo_cgp_facts::{
    CanCheckOmittedLifetime, CanDecodeSymbol, CanFindOwnerImpl, CanFindSimilarField, CanNameMember,
    CanPrintTy, CanReadFieldBound, FieldBound, HasFieldBoundType, HasProjectionMismatchType,
    HasTraitRefType, ProjectionMismatch,
};
use cgp::prelude::*;

use crate::type_mismatch::CanNameFieldTypeMismatch;
use crate::{
    CanFindFieldIssue, CanNameTupleIndex, CanReadRequiredFieldType, CanRecognizeNamedFields, Field,
    FieldFix, FieldIssue, FieldLeaf, FieldTyText,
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
/// - With a `mismatch`, the cause is on the struct that declares the field, as
///   `field_type_mismatch` finds it.
/// - Without one, the cause has the issue of [`field_issue`]. Only a field that is missing has all
///   facts for its `help`s. Adding it is confirmed to help exactly when the struct declares its
///   fields by name, and has an impl of `HasField` for another one. A struct of another crate has
///   at most a similar field, where it has such an impl.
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
    CanNameFieldTypeMismatch,
    CanFindFieldIssue,
    CanRecognizeNamedFields,
    CanFindOwnerImpl,
    CanReadRequiredFieldType,
    CanFindSimilarField,
    CanNameTupleIndex,
    CanCheckOmittedLifetime,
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
        let cause = self.field_type_mismatch(owner, name, mismatch);
        return Some(FieldLeaf::FieldTypeMismatch(cause));
    }
    let name = self.decode_symbol(tag)?;
    let issue = self.field_issue(owner, &name);
    let derives = self.owner_has_impl_of(trait_did, owner);
    let fix = match issue {
        FieldIssue::Missing => {
            let ty = parent.and_then(|parent| self.required_field_type(parent, bound));
            let written = ty.map(|ty| {
                let text = self.print_ty(ty);
                if self.omits_lifetime(ty) {
                    FieldTyText::OmitsLifetime(text)
                } else {
                    FieldTyText::Writable(text)
                }
            });
            FieldFix {
                // A struct without an impl for any field may lack the derive as well.
                confirmed: self.has_named_fields(owner) && derives,
                ty: written,
                similar: self.similar_field(owner, &name),
                index_tag: self.tuple_index_tag(owner, &name),
            }
        }
        // The program can read another field of the struct only when the struct derives them.
        FieldIssue::Foreign { .. } if derives => FieldFix {
            similar: self.similar_field(owner, &name),
            ..FieldFix::default()
        },
        FieldIssue::Foreign { .. } | FieldIssue::Present | FieldIssue::PresentViaDeref { .. } => {
            FieldFix::default()
        }
    };
    Some(FieldLeaf::Field(Field {
        name,
        owner: self.print_ty(owner),
        issue,
        fix,
    }))
}
