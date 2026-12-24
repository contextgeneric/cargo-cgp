//! Naming the cause that a requirement on extensible data is.

use cargo_cgp_facts::{
    CanFindOwnerImpl, HasProjectionMismatchType, HasTraitRefType, HasTyType, ProjectionMismatch,
};
use cargo_cgp_partial::CanReadPartial;
use cgp::prelude::*;

use crate::builder_cause::{CanNameFieldState, CanNameUnsetFields};
use crate::missing_trait::CanNameMissingDataTrait;
use crate::variant_cause::{
    CanNameExtraction, CanNameMissingVariant, CanNamePayloadMismatch, CanNameVariantsLeft,
};
use crate::{
    CanNameMember, CanReadDataBound, DataBound, DataLeaf, DataOperation, HasDataBoundType,
};

/// The cause that the requirement `bound` on extensible data is, under the obligation `parent`.
/// With a `mismatch`, the type implements the trait, and an associated type of it is another than
/// the required one.
///
/// A builder's or an extractor's type records the state of each field or variant, so the cause
/// names the one that the operation finds in the wrong state:
///
/// - **An update of a field:** the state that `mismatch` requires is not the field's.
/// - **A finalize:** the fields that a builder does not hold, or the variants that an extractor can
///   still yield.
/// - **An extraction:** the enum lacks the variant, or the extractor has ruled it out.
/// - **An enum from a variant:** the payload is of another type, or the enum lacks the variant.
/// - **A trait that a derive alone implements:** the type lacks it, or a builder or an extractor
///   was given where the struct or enum belongs.
///
/// `None` for a requirement that is on no extensible data, or that none of these explains. An
/// update of a field that the struct lacks is a cause of the field, which
/// [`unknown_field_update`](crate::CanNameUnknownField::unknown_field_update) names.
///
/// Precondition: `bound` does not hold, or `mismatch` is the one on an associated type of it. No
/// lifetime in `bound` or `parent` is one that a `for<'a>` around it introduces. Beside them, that
/// of [`CanPrintTy`](cargo_cgp_facts::CanPrintTy).
#[cgp_fn(CanNameDataCause)]
#[uses(
    CanReadDataBound,
    CanReadPartial,
    CanNameFieldState,
    CanNameUnsetFields,
    CanNameExtraction,
    CanNameVariantsLeft,
    CanNameBuiltVariant,
    CanNameMissingDataTrait
)]
#[use_type(
    HasTraitRefType.TraitRef,
    HasDataBoundType.{open DataBound, open DataOperation},
    HasProjectionMismatchType.{open ProjectionMismatch},
)]
pub fn data_cause(
    &self,
    bound: TraitRef,
    parent: Option<TraitRef>,
    mismatch: Option<&ProjectionMismatch>,
) -> Option<DataLeaf> {
    let bound: DataBound = self.data_bound(bound)?;
    let owner = bound.owner;
    match (bound.operation, mismatch) {
        (DataOperation::UpdateField(tag), Some(mismatch)) => {
            self.field_state_cause(owner, tag, mismatch)
        }
        // A partial value is no enum to build, so it goes on to the missing trait below.
        (DataOperation::FromVariant(tag), _) if self.read_partial(owner).is_none() => {
            self.built_variant_cause(bound, tag, parent, mismatch)
        }
        (_, Some(_)) | (DataOperation::UpdateField(_), None) => None,
        (DataOperation::FinalizeBuild, None) => self
            .unset_fields_cause(owner, bound.trait_did)
            .map(DataLeaf::FieldsNotSet),
        (DataOperation::ExtractField(tag), None) => self.extraction_cause(owner, tag),
        (DataOperation::FinalizeExtract, None) => self
            .variants_left_cause(owner)
            .map(DataLeaf::VariantsNotExtracted),
        (DataOperation::FromVariant(_) | DataOperation::Other, None) => {
            self.missing_data_trait(bound, parent)
        }
    }
}

/// The cause that building the enum of `bound` from the variant `tag` is.
///
/// Postcondition: with a `mismatch`, the cause is the variant's payload. Without one, it is the
/// variant where the enum has an impl of the trait for another one, since the derive writes an impl
/// for each variant. An enum without such an impl lacks the trait. A tag that names no variant has
/// no cause.
#[cgp_fn(CanNameBuiltVariant)]
#[uses(
    CanNameMember,
    CanNamePayloadMismatch,
    CanFindOwnerImpl,
    CanNameMissingVariant,
    CanNameMissingDataTrait
)]
#[use_type(
    HasTyType.Ty,
    HasTraitRefType.TraitRef,
    HasDataBoundType.{open DataBound},
    HasProjectionMismatchType.{open ProjectionMismatch},
)]
pub fn built_variant_cause(
    &self,
    bound: DataBound,
    tag: Ty,
    parent: Option<TraitRef>,
    mismatch: Option<&ProjectionMismatch>,
) -> Option<DataLeaf> {
    let name = self.member_name(tag)?;
    if let Some(mismatch) = mismatch {
        let cause = self.payload_mismatch(bound.owner, name, mismatch);
        return Some(DataLeaf::VariantTypeMismatch(cause));
    }
    if self.owner_has_impl_of(bound.trait_did, bound.owner) {
        let cause = self.missing_variant(bound.owner, name);
        return Some(DataLeaf::MissingVariant(cause));
    }
    self.missing_data_trait(bound, parent)
}
