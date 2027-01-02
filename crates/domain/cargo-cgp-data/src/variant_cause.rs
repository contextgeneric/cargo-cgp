//! Naming the causes that a variant of an enum is.

use cargo_cgp_facts::{
    CanNameMember, CanPrintTy, CanResolveProjection, HasProjectionMismatchType, HasTyType,
    ProjectionMismatch,
};
use cargo_cgp_partial::{HasPartialReadType, Marker, PartialRead};
use cgp::prelude::*;

use crate::partial_kind::CanReadExtractor;
use crate::{
    CanFindSimilarVariant, DataLeaf, MissingVariant, VariantAlreadyExtracted, VariantTypeMismatch,
    VariantsNotExtracted,
};

/// The cause that the enum `owner` lacks the variant `name`, with a similar one.
#[cgp_fn(CanNameMissingVariant)]
#[uses(CanFindSimilarVariant, CanPrintTy)]
#[use_type(HasTyType.Ty)]
pub fn missing_variant(&self, owner: Ty, name: String) -> MissingVariant {
    MissingVariant {
        similar: self.similar_variant(owner, &name),
        owner: self.print_ty(owner),
        name,
    }
}

/// The cause that an extraction of the variant `tag` from the extractor `owner` is.
///
/// Postcondition: the cause is a missing variant where the enum declares none of the name, and one
/// that is already extracted where the extractor has ruled it out. A variant that is still there
/// has no cause, and neither has a type that is no extractor, or a tag that names no variant.
#[cgp_fn(CanNameExtraction)]
#[uses(CanReadExtractor, CanNameMember, CanNameMissingVariant, CanPrintTy)]
#[use_type(HasTyType.Ty, HasPartialReadType.{open PartialRead})]
pub fn extraction_cause(&self, owner: Ty, tag: Ty) -> Option<DataLeaf> {
    let extractor: PartialRead = self.read_extractor(owner)?;
    let name = self.member_name(tag)?;
    match extractor.members.marker_of(&name) {
        None => Some(DataLeaf::MissingVariant(
            self.missing_variant(extractor.target, name),
        )),
        Some(Marker::Void) => Some(DataLeaf::VariantAlreadyExtracted(VariantAlreadyExtracted {
            name,
            owner: self.print_ty(extractor.target),
        })),
        Some(_) => None,
    }
}

/// The cause that the end of a match on the extractor `owner` is: the variants that are left, in
/// the order of their declarations. There is none without a variant left, and when `owner` is no
/// extractor.
#[cgp_fn(CanNameVariantsLeft)]
#[uses(CanReadExtractor, CanPrintTy)]
#[use_type(HasTyType.Ty, HasPartialReadType.{open PartialRead})]
pub fn variants_left_cause(&self, owner: Ty) -> Option<VariantsNotExtracted> {
    let extractor: PartialRead = self.read_extractor(owner)?;
    let names = extractor.members.with_marker(Marker::Present);
    (!names.is_empty()).then(|| VariantsNotExtracted {
        names,
        owner: self.print_ty(extractor.target),
    })
}

/// The cause that `mismatch` is, where the variant `name` of the enum `owner` has to hold another
/// type than it does.
///
/// Postcondition: a payload that the program does not settle, such as that of a variant which the
/// enum lacks, reads as `_`.
#[cgp_fn(CanNamePayloadMismatch)]
#[uses(CanResolveProjection, CanPrintTy)]
#[use_type(HasTyType.Ty, HasProjectionMismatchType.{open ProjectionMismatch})]
pub fn payload_mismatch(
    &self,
    owner: Ty,
    name: String,
    mismatch: &ProjectionMismatch,
) -> VariantTypeMismatch {
    let actual = self.resolve_projection(mismatch.alias);
    VariantTypeMismatch {
        name,
        owner: self.print_ty(owner),
        expected: self.print_ty(mismatch.expected),
        actual: actual.map_or_else(|| "_".to_owned(), |ty| self.print_ty(ty)),
    }
}
