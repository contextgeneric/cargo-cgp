//! Telling whether a function reads a field from its context or from one of its arguments.

use cargo_cgp_facts::{
    BoundParts, CanReadBoundParts, CanReadComponentKey, CanReadProviderContext, HasBoundPartsType,
    HasTraitRefType, HasTyType,
};
use cgp::prelude::*;

use crate::{CanFindFieldOwner, ReadSource};

/// What the function reads a field of the type `owner` from, where the impl of `parent` asks for
/// the read.
///
/// The impl of a provider trait serves the context that its bound names. Any other trait is that of
/// a `#[cgp_fn]`, a `#[cgp_module]`, or an impl on the context itself, and its `Self` is the
/// context. A builder stands for the struct that it builds on both sides.
///
/// Postcondition: `None` exactly when `parent` is `None`, or is a provider trait without a context.
/// Otherwise [`Context`](ReadSource::Context) exactly when `owner` is the type of the function's
/// context. An argument that has the type of the context, as `other: &Self` has, is told as the
/// context, since the requirement gives the type alone.
///
/// Precondition: that of [`CanReadBoundParts`], and the lifetimes of `owner` are erased.
#[cgp_fn(CanTellReadSource)]
#[uses(
    CanReadBoundParts,
    CanReadComponentKey,
    CanReadProviderContext,
    CanFindFieldOwner
)]
#[use_type(
    HasTyType.Ty,
    HasTraitRefType.TraitRef,
    HasBoundPartsType.{open BoundParts},
)]
pub fn read_source(&self, owner: Ty, parent: Option<TraitRef>) -> Option<ReadSource> {
    let parent = parent?;
    let parts: BoundParts = self.bound_parts(parent);
    let context = if self.component_key_of(parts.trait_did).is_some() {
        self.provider_context(parent)?
    } else {
        parts.owner
    };
    Some(if self.field_owner(owner) == self.field_owner(context) {
        ReadSource::Context
    } else {
        ReadSource::Argument
    })
}
