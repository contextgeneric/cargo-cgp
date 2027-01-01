//! Naming the cause that an unmet lookup in a wiring table is.

use cargo_cgp_cause::HasLeafType;
use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{
    BoundParts, CanNameTrait, CanPrintTy, CanReadBoundParts, HasBoundPartsType, HasTraitRefType,
    HasTyType,
};
use cargo_cgp_wiring::{
    CanNameMissingComponent, CanNameMissingEntry, CanNameMissingPath, WiringLeaf,
};
use cgp::core::field::impls::CanUpcast;
use cgp::prelude::*;

use crate::{
    CanDecideCoreProviderHint, CanDecideDelegateLeaf, CanFindMisdirectedImpl,
    CanFindProvidedComponents, CanFindWrappingAdapters, CanWriteEntryStatement, DelegateLeafShape,
    HasUnmetLookupType, NotAProvider, NotAProviderFix, ProviderLeaf, UnmetLookup,
};

/// The cause that `wired`, a type that the obligation `parent` needs as a provider, is none, with
/// what its `help`s name and the impl of `wired` whose header names the wrong trait.
///
/// Precondition: `parent` is on `wired`, since each fix is found for the type that `parent` is on,
/// and `wired` has no impl of its trait, as [`core_provider_hint`] asks.
///
/// [`core_provider_hint`]: CanDecideCoreProviderHint::core_provider_hint
#[cgp_fn(CanNameNotAProvider)]
#[uses(
    CanPrintTy,
    CanReadBoundParts,
    CanNameTrait,
    CanFindWrappingAdapters,
    CanWriteEntryStatement,
    CanFindProvidedComponents,
    CanDecideCoreProviderHint,
    CanFindMisdirectedImpl
)]
#[use_type(HasTyType.Ty, HasTraitRefType.TraitRef, HasBoundPartsType.{open BoundParts})]
pub fn not_a_provider(&self, wired: Ty, parent: TraitRef) -> NotAProvider {
    let BoundParts { trait_did, .. } = self.bound_parts(parent);
    let adapters = self.wrapping_adapters(parent);
    NotAProvider {
        provider: self.print_ty(wired),
        provider_trait: self.trait_name(trait_did),
        fix: NotAProviderFix {
            statement: self.entry_statement(parent, &adapters),
            adapters,
            provides: self.provided_components(parent),
            core: self.core_provider_hint(parent),
            misdirected_impls: self.misdirected_impl(parent).into_iter().collect(),
        },
    }
}

/// The cause that `lookup` is, which is dropped when it is a dead-end.
///
/// Postcondition: the cause is the one that [`delegate_leaf_shape`] gives the shape of, about the
/// owner and the key of `lookup`. The table of the context lacks a component or a path, that of a
/// provider an entry, and any other owner is a provider for other arguments or no provider.
///
/// [`delegate_leaf_shape`]: CanDecideDelegateLeaf::delegate_leaf_shape
#[cgp_fn(CanNameUnmetLookup)]
#[uses(
    CanDecideDelegateLeaf,
    CanNameMissingComponent,
    CanNameMissingPath,
    CanNameMissingEntry,
    CanNameNotAProvider
)]
#[use_type(HasLeafType.Leaf, HasUnmetLookupType.{open UnmetLookup})]
pub fn unmet_lookup_cause(&self, lookup: &UnmetLookup) -> Claim<Leaf>
where
    WiringLeaf: CanUpcast<Leaf>,
    ProviderLeaf: CanUpcast<Leaf>,
{
    let UnmetLookup { owner, key, .. } = *lookup;
    let leaf = PhantomData::<Leaf>;
    let Some(shape) = self.delegate_leaf_shape(lookup) else {
        return Claim::Drop;
    };
    Claim::Take(match shape {
        DelegateLeafShape::Wiring => {
            WiringLeaf::MissingWiring(self.missing_component(owner, key)).upcast(leaf)
        }
        DelegateLeafShape::RedirectWiring => {
            WiringLeaf::MissingRedirectWiring(self.missing_path(owner, key)).upcast(leaf)
        }
        DelegateLeafShape::DispatchEntry => {
            WiringLeaf::MissingDispatchEntry(self.missing_entry(owner, key)).upcast(leaf)
        }
        DelegateLeafShape::OtherArguments(cause) => {
            ProviderLeaf::ProviderForOtherArguments(cause).upcast(leaf)
        }
        // The shape is decided only under a parent.
        DelegateLeafShape::NotAProvider => {
            let Some(parent) = lookup.parent else {
                return Claim::Drop;
            };
            ProviderLeaf::NotAProvider(self.not_a_provider(owner, parent)).upcast(leaf)
        }
    })
}
