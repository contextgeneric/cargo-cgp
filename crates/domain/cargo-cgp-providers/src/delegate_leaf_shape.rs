//! Deciding what an unmet `DelegateComponent<Key>` leaf shows.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/causes/providers.md`.

use cargo_cgp_facts::{
    BoundParts, CanFindOwnerImpl, CanReadBoundParts, CanReadComponentKey, CanSplitPath,
    HasBoundPartsType,
};
use cgp::prelude::*;

use crate::{
    CanFindOtherArguments, CanMatchKey, HasUnmetLookupType, ProviderForOtherArguments, UnmetLookup,
};

/// Which leaf an unmet `DelegateComponent<Key>` is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DelegateLeafShape {
    /// A redirect path the context does not terminate.
    RedirectWiring,
    /// A component the context does not wire.
    Wiring,
    /// A provider that implements the parent's trait for other arguments, with its cause.
    OtherArguments(ProviderForOtherArguments),
    /// An entry missing from a table other than the context's.
    DispatchEntry,
    /// A type wired where a provider was expected.
    NotAProvider,
}

/// Whether `lookup` is the one that a provider trait makes for its provider, where `above` is the
/// obligation above the lookup: the trait's delegation blanket looks its own component up in the
/// table of the type that it is asked of. Any other lookup is a bound that the program wrote, or
/// one that CGP writes for a table, so its owner is meant as a table.
///
/// A provider that asks for its own component in its own table by a bound counts too, since nothing
/// tells its lookup from the blanket's. So does any lookup below CGP's `CanUseComponent`, whose
/// impl has the form of a delegation blanket. The walk drops that trait before it reaches this
/// decision. The arguments of the keys are not compared.
#[cgp_fn(CanRecognizeForwardedLookup)]
#[uses(CanReadComponentKey, CanMatchKey)]
#[use_type(HasUnmetLookupType.{open UnmetLookup}, HasBoundPartsType.{open BoundParts})]
pub fn is_forwarded_lookup(&self, lookup: &UnmetLookup, above: &BoundParts) -> bool {
    above.owner == lookup.owner
        && self
            .component_key_of(above.trait_did)
            .is_some_and(|component| self.key_covers(component, lookup.key))
}

/// The shape of an unmet `DelegateComponent<Key>` leaf, or `None` when it is a routing dead-end
/// rather than a root cause. The cases, in the order they are decided:
///
/// - on the **context** itself: the component it does not wire, or for a redirect path, the path;
/// - with **no parent**: a dead-end, since every root of the walk is a consumer, provider, blanket,
///   or data obligation, so a `DelegateComponent` leaf below it has a parent;
/// - **not [forwarded]** by the parent: the entry that the table lacks. The table can be empty, or
///   the provider's own;
/// - on a **provider with an impl of its own** of the parent's trait: the blanket was tried only
///   because that impl did not unify, so the provider implements the trait for other arguments when
///   one argument explains the mismatch, and the lookup is a dead-end otherwise, as for a pipeline
///   stage fed an input the walk does not know;
/// - on an owner that **wires some other key**: the entry that this aggregate provider lacks;
/// - on **any other type**: a type wired where a provider was expected.
///
/// Postcondition: [`provider_for_other_arguments`], which takes the solver, is asked for at most
/// once, and only for a forwarded lookup on a provider with an impl of its own.
///
/// [forwarded]: CanRecognizeForwardedLookup::is_forwarded_lookup
/// [`provider_for_other_arguments`]: CanFindOtherArguments::provider_for_other_arguments
#[cgp_fn(CanDecideDelegateLeaf)]
#[uses(
    CanSplitPath,
    CanFindOwnerImpl,
    CanReadBoundParts,
    CanRecognizeForwardedLookup,
    CanFindOtherArguments
)]
#[use_type(HasUnmetLookupType.{open UnmetLookup}, HasBoundPartsType.{open BoundParts})]
pub fn delegate_leaf_shape(&self, lookup: &UnmetLookup) -> Option<DelegateLeafShape> {
    let owner = lookup.owner;
    if owner == lookup.context {
        return Some(if self.split_path(lookup.key).is_some() {
            DelegateLeafShape::RedirectWiring
        } else {
            DelegateLeafShape::Wiring
        });
    }
    let parent = lookup.parent?;
    let above: BoundParts = self.bound_parts(parent);
    if !self.is_forwarded_lookup(lookup, &above) {
        return Some(DelegateLeafShape::DispatchEntry);
    }
    if self.owner_has_impl_of(above.trait_did, owner) {
        return self
            .provider_for_other_arguments(parent)
            .map(DelegateLeafShape::OtherArguments);
    }
    Some(if self.owner_has_impl_of(lookup.lookup_trait, owner) {
        DelegateLeafShape::DispatchEntry
    } else {
        DelegateLeafShape::NotAProvider
    })
}
