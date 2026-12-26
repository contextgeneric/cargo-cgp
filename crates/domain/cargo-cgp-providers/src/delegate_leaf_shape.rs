//! Deciding what an unmet `DelegateComponent<Key>` leaf shows.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/causes/providers.md`.

use cargo_cgp_facts::{
    BoundParts, CanFindOwnerImpl, CanReadBoundParts, CanSplitPath, HasBoundPartsType,
};
use cgp::prelude::*;

use crate::{
    CanFindOtherArguments, CanRecognizeBlanketDeadEnd, HasUnmetLookupType,
    ProviderForOtherArguments, UnmetLookup,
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

/// The shape of an unmet `DelegateComponent<Key>` leaf, or `None` when it is a routing dead-end
/// rather than a root cause. The cases, in the order they are decided:
///
/// - on the **context** itself: the component it does not wire, or for a redirect path, the path;
/// - with **no parent**: a dead-end, since every root of the walk is a consumer, provider, blanket,
///   or data obligation, so a `DelegateComponent` leaf below it has a parent;
/// - on a **provider reached through its own delegation blanket** although it implements the
///   parent's trait: the blanket was tried only because that impl did not unify, so the provider
///   implements the trait for other arguments when one argument explains the mismatch, and the
///   lookup is a dead-end otherwise, as for a pipeline stage fed an input the walk does not know.
///   A redirect path there is an aggregate provider's own `open`
///   redirect, so it names the entry missing from that provider's table in place of the other
///   arguments, and is dropped where those arguments are not found;
/// - on a **table**: the entry that it lacks. The owner is one when the key is a redirect path,
/// when the parent is on another type, whether that type holds the table or names it in a bound,
/// and when the owner wires some other key. The second sign alone tells a table without any entry;
/// - on **any other type**: a type wired where a provider was expected.
///
/// Postcondition: [`provider_for_other_arguments`], which takes the solver, is asked for at most
/// once, and only on a blanket dead-end under a parent off the context.
///
/// [`provider_for_other_arguments`]: CanFindOtherArguments::provider_for_other_arguments
#[cgp_fn(CanDecideDelegateLeaf)]
#[uses(
    CanSplitPath,
    CanFindOwnerImpl,
    CanReadBoundParts,
    CanRecognizeBlanketDeadEnd,
    CanFindOtherArguments
)]
#[use_type(HasUnmetLookupType.{open UnmetLookup}, HasBoundPartsType.{open BoundParts})]
pub fn delegate_leaf_shape(&self, lookup: &UnmetLookup) -> Option<DelegateLeafShape> {
    let owner = lookup.owner;
    let key_is_path = self.split_path(lookup.key).is_some();
    if owner == lookup.context {
        return Some(if key_is_path {
            DelegateLeafShape::RedirectWiring
        } else {
            DelegateLeafShape::Wiring
        });
    }
    let parent = lookup.parent?;
    if self.is_blanket_dead_end(owner, parent) {
        let other_arguments = self.provider_for_other_arguments(parent)?;
        return Some(if key_is_path {
            DelegateLeafShape::DispatchEntry
        } else {
            DelegateLeafShape::OtherArguments(other_arguments)
        });
    }
    let parent_parts: BoundParts = self.bound_parts(parent);
    if key_is_path
        || parent_parts.owner != owner
        || self.owner_has_impl_of(lookup.lookup_trait, owner)
    {
        return Some(DelegateLeafShape::DispatchEntry);
    }
    Some(DelegateLeafShape::NotAProvider)
}
