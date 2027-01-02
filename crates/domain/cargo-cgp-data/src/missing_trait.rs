//! Naming the cause that a missing trait of extensible data is.

use cargo_cgp_facts::{
    CanCheckDerive, CanNameDataDerive, CanNameItem, CanPrintTy, HasTraitRefType,
};
use cargo_cgp_partial::{CanReadPartial, HasPartialReadType, PartialRead};
use cgp::prelude::*;

use crate::data_call::CanSuggestCall;
use crate::{
    CanFindPartialCounterpart, CanNameOnlyMethod, CanReadDataBound, DataBound, DataLeaf,
    DataTraitUnimplemented, HasDataBoundType, PartialLacksDataTrait, SuggestedCall,
};

/// The cause that `bound` is, below the obligation `parent`, where a derive alone implements its
/// trait.
///
/// Postcondition:
///
/// - On a builder or an extractor, the cause is that the value was given where its struct or enum
///   belongs. It has the call that takes such a value, where `parent` is an operation on the same
///   value that has one, and the call holds for the value.
/// - On any other type, the cause is that the type lacks the trait. It has the derive where the
///   program can add it to the type.
/// - A trait that no derive implements has no cause.
#[cgp_fn(CanNameMissingDataTrait)]
#[uses(
    CanNameDataDerive,
    CanReadPartial,
    CanNameItem,
    CanCheckDerive,
    CanSuggestPartialCall,
    CanPrintTy
)]
#[use_type(
    HasTraitRefType.TraitRef,
    HasDataBoundType.{open DataBound},
    HasPartialReadType.{open PartialRead},
)]
pub fn missing_data_trait(&self, bound: DataBound, parent: Option<TraitRef>) -> Option<DataLeaf> {
    let derive = self.data_derive(bound.trait_did)?;
    let trait_name = self.item_name(bound.trait_did);
    let partial: Option<PartialRead> = self.read_partial(bound.owner);
    if let Some(partial) = partial {
        return Some(DataLeaf::PartialLacksDataTrait(PartialLacksDataTrait {
            kind: partial.kind,
            target: self.print_ty(partial.target),
            trait_name,
            replacement: parent.and_then(|parent| self.partial_call(bound, parent)),
        }));
    }
    let applies = self.derive_applies(bound.owner, derive);
    Some(DataLeaf::DataTraitUnimplemented(DataTraitUnimplemented {
        owner: self.print_ty(bound.owner),
        trait_name,
        derive: applies.then(|| derive.to_owned()),
    }))
}

/// The call that takes the partial value of `bound` in place of the operation `parent`, or `None`
/// when `parent` is on another value, or has no such call that holds for the value.
#[cgp_fn(CanSuggestPartialCall)]
#[uses(
    CanReadDataBound,
    CanFindPartialCounterpart,
    CanNameOnlyMethod,
    CanSuggestCall
)]
#[use_type(HasTraitRefType.TraitRef, HasDataBoundType.{open DataBound})]
pub fn partial_call(&self, bound: DataBound, parent: TraitRef) -> Option<SuggestedCall> {
    let called: DataBound = self.data_bound(parent)?;
    if called.owner != bound.owner {
        return None;
    }
    let call = self.partial_counterpart(parent)?;
    self.suggested_call(call, Some(self.only_method(called.trait_did)?))
}
