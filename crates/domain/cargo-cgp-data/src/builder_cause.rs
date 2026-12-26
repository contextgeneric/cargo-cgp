//! Naming the causes that the state of a builder is.

use cargo_cgp_facts::{
    CanFindSimilarField, CanNameMember, CanPrintTy, CanReadFieldBound, FieldBound, HasDefIdType,
    HasFieldBoundType, HasProjectionMismatchType, HasTraitRefType, HasTyType, ProjectionMismatch,
};
use cargo_cgp_fields::{Field, FieldFix, FieldIssue};
use cargo_cgp_partial::{HasPartialReadType, Marker, PartialRead};
use cgp::prelude::*;

use crate::data_call::CanSuggestCall;
use crate::partial_kind::CanReadBuilder;
use crate::steps::CanGatherSteps;
use crate::{
    CanFindOptionalConversion, CanNameOnlyMethod, CanReadDataBound, CanReadRequiredState,
    DataBound, DataLeaf, DataOperation, FieldAlreadySet, FieldNotOptional, FieldsAreOptional,
    FieldsNotSet, HasDataBoundType, NeededState,
};

/// The cause that the update or the read `bound` of a builder's field is, where the struct has no
/// such field.
///
/// Postcondition: `Some` exactly when `bound` is an update or a read on a builder, its tag names a
/// field, and the struct declares none of that name. The cause names the struct that the builder
/// builds, and a similar field of it. Adding the field is never confirmed to help. A read would
/// then find it unset. An update would work, but a field that the struct needs from elsewhere can
/// still be unset, as when a merged record has the field under another name.
///
/// Precondition: `bound` does not hold, and not only for an associated type of it. Beside it, that
/// of [`CanPrintTy`].
#[cgp_fn(CanNameUnknownField)]
#[uses(
    CanReadDataBound,
    CanReadFieldBound,
    CanReadBuilder,
    CanNameMember,
    CanFindSimilarField,
    CanPrintTy
)]
#[use_type(
    HasTraitRefType.TraitRef,
    HasDataBoundType.{open DataBound, open DataOperation},
    HasFieldBoundType.{open FieldBound},
    HasPartialReadType.{open PartialRead},
)]
pub fn unknown_field(&self, bound: TraitRef) -> Option<Field> {
    let read: Option<FieldBound> = self.field_bound(bound);
    let (owner, tag) = if let Some(read) = read {
        (read.owner, read.tag)
    } else {
        let bound: DataBound = self.data_bound(bound)?;
        let DataOperation::UpdateField(tag) = bound.operation else {
            return None;
        };
        (bound.owner, tag)
    };
    let builder: PartialRead = self.read_builder(owner)?;
    let name = self.member_name(tag)?;
    if builder.members.marker_of(&name).is_some() {
        return None;
    }
    Some(Field {
        owner: self.print_ty(builder.target),
        issue: FieldIssue::Missing,
        fix: FieldFix {
            similar: self.similar_field(builder.target, &name),
            ..FieldFix::default()
        },
        name,
    })
}

/// The cause that `mismatch` is, for an update of the field `tag` on the builder `owner`, where the
/// field is in another state than the update needs.
///
/// Postcondition: the cause is the field that is
///
/// - already set, where the update needs it unset and the builder holds it;
/// - not set, where the update needs it set and the builder does not hold it;
/// - not optional, where the update needs it optional and the builder holds it plainly or not at
///   all. The conversion to an optional builder comes with it where the builder takes it;
/// - optional, where the update needs it unset or set and the builder holds it as optional. The
///   cause says which of the two the update needs.
///
/// No other pair of states has a cause, and neither has a type that is no builder, or a tag that
/// names no field of the struct.
///
/// Precondition: `mismatch` is on the update, and `owner` holds no lifetime that a `for<'a>` around
/// it introduces. Beside them, that of [`CanPrintTy`].
#[cgp_fn(CanNameFieldState)]
#[uses(
    CanReadBuilder,
    CanNameMember,
    CanReadRequiredState,
    CanGatherSteps,
    CanFindOptionalConversion,
    CanSuggestCall,
    CanPrintTy
)]
#[use_type(
    HasTyType.Ty,
    HasPartialReadType.{open PartialRead},
    HasProjectionMismatchType.{open ProjectionMismatch},
)]
pub fn field_state_cause(
    &self,
    owner: Ty,
    tag: Ty,
    mismatch: &ProjectionMismatch,
) -> Option<DataLeaf> {
    let builder: PartialRead = self.read_builder(owner)?;
    let target = builder.target;
    let name = self.member_name(tag)?;
    let required = self.required_state(mismatch)?;
    let found = builder.members.marker_of(&name)?;
    let owner_name = self.print_ty(target);
    match (required, found) {
        (Marker::Nothing, Marker::Present) => Some(DataLeaf::FieldAlreadySet(FieldAlreadySet {
            steps: self.steps_fix(target, std::slice::from_ref(&name), None),
            name,
            owner: owner_name,
        })),
        (Marker::Present, Marker::Nothing) => Some(DataLeaf::FieldsNotSet(FieldsNotSet {
            steps: self.steps_fix(target, std::slice::from_ref(&name), None),
            names: vec![name],
            owner: owner_name,
        })),
        (Marker::Optional, Marker::Nothing | Marker::Present) => {
            let convert = self.optional_conversion(owner);
            Some(DataLeaf::FieldNotOptional(FieldNotOptional {
                name,
                owner: owner_name,
                convert: convert.and_then(|call| self.suggested_call(call, None)),
            }))
        }
        (Marker::Nothing, Marker::Optional) => {
            Some(DataLeaf::FieldsAreOptional(FieldsAreOptional {
                names: vec![name],
                owner: owner_name,
                needed: NeededState::Unset,
            }))
        }
        (Marker::Present, Marker::Optional) => {
            Some(DataLeaf::FieldsAreOptional(FieldsAreOptional {
                names: vec![name],
                owner: owner_name,
                needed: NeededState::Set,
            }))
        }
        _ => None,
    }
}

/// The cause that a finalize of the builder `owner` is, by the trait `finalize`: the fields that
/// the builder does not hold plainly.
///
/// Postcondition: the cause names every field of the struct that the builder does not hold in any
/// form, in the order of their declarations. Where there is none, it names every field that the
/// builder holds as optional, which has to be set. There is no cause when every field is set, and
/// when `owner` is no builder.
#[cgp_fn(CanNameUnsetFields)]
#[uses(CanReadBuilder, CanGatherSteps, CanNameOnlyMethod, CanPrintTy)]
#[use_type(
    HasDefIdType.DefId,
    HasTyType.Ty,
    HasPartialReadType.{open PartialRead},
)]
pub fn unset_fields_cause(&self, owner: Ty, finalize: DefId) -> Option<DataLeaf> {
    let builder: PartialRead = self.read_builder(owner)?;
    let owner = self.print_ty(builder.target);
    let members = builder.members.0.iter();
    let names: Vec<String> = members
        .filter(|(_, marker)| !matches!(marker, Marker::Present | Marker::Optional))
        .map(|(name, _)| name.clone())
        .collect();
    if !names.is_empty() {
        return Some(DataLeaf::FieldsNotSet(FieldsNotSet {
            steps: self.steps_fix(builder.target, &names, self.only_method(finalize)),
            owner,
            names,
        }));
    }
    let names = builder.members.with_marker(Marker::Optional);
    (!names.is_empty()).then_some(DataLeaf::FieldsAreOptional(FieldsAreOptional {
        names,
        owner,
        needed: NeededState::Set,
    }))
}

/// The cause that the read `bound` of a builder's field is, where the builder does not hold the
/// field plainly.
///
/// Postcondition: `Some` exactly when `bound` is a requirement on a field that its tag names, on a
/// builder whose field of that name is not set, or is held as optional and has to be set. A field
/// that the builder holds in any other state is judged on its own type, and one that the struct
/// lacks is the cause that [`unknown_field`](CanNameUnknownField::unknown_field) names.
///
/// Precondition: `bound` does not hold, and not only for its `Value`. Beside it, that of
/// [`CanPrintTy`].
#[cgp_fn(CanNameUnsetRead)]
#[uses(
    CanReadFieldBound,
    CanNameMember,
    CanReadBuilder,
    CanGatherSteps,
    CanPrintTy
)]
#[use_type(
    HasTraitRefType.TraitRef,
    HasFieldBoundType.{open FieldBound},
    HasPartialReadType.{open PartialRead},
)]
pub fn unset_field_read(&self, bound: TraitRef) -> Option<DataLeaf> {
    let bound: FieldBound = self.field_bound(bound)?;
    let name = self.member_name(bound.tag)?;
    let builder: PartialRead = self.read_builder(bound.owner)?;
    let owner = self.print_ty(builder.target);
    match builder.members.marker_of(&name)? {
        Marker::Nothing => Some(DataLeaf::FieldsNotSet(FieldsNotSet {
            steps: self.steps_fix(builder.target, std::slice::from_ref(&name), None),
            owner,
            names: vec![name],
        })),
        Marker::Optional => Some(DataLeaf::FieldsAreOptional(FieldsAreOptional {
            names: vec![name],
            owner,
            needed: NeededState::Set,
        })),
        Marker::Present | Marker::Void | Marker::Other => None,
    }
}
