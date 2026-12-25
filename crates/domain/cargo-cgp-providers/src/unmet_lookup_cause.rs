//! Naming the cause that an unmet lookup in a wiring table is.

use cargo_cgp_cause::HasLeafType;
use cargo_cgp_claim::Claim;
use cargo_cgp_facts::{
    CanPrintTy, DeadEndLookupRecognizer, DeadEndLookupRecognizerComponent, HasTraitRefType,
    HasTyType,
};
use cargo_cgp_wiring::{
    CanNameMissingComponent, CanNameMissingEntry, CanNameMissingPath, WiringLeaf,
};
use cgp::core::field::impls::CanUpcast;
use cgp::prelude::*;

use crate::{
    CanDecideCoreProviderHint, CanDecideDelegateLeaf, CanFindProvidedComponents,
    CanFindWrappingAdapters, CanNameTrait, CanReadUnmetLookup, DelegateLeafShape,
    HasUnmetLookupType, NotAProvider, NotAProviderFix, ProviderLeaf, UnmetLookup,
};

/// The cause that `wired`, a type that the obligation `parent` needs as a provider, is none, with
/// what its `help`s name.
///
/// Precondition: `parent` is on `wired`, since each fix is found for the type that `parent` is on,
/// and `wired` has no impl of its trait, as [`core_provider_hint`] asks.
///
/// [`core_provider_hint`]: CanDecideCoreProviderHint::core_provider_hint
#[cgp_fn(CanNameNotAProvider)]
#[uses(
    CanPrintTy,
    CanNameTrait,
    CanFindWrappingAdapters,
    CanFindProvidedComponents,
    CanDecideCoreProviderHint
)]
#[use_type(HasTyType.Ty, HasTraitRefType.TraitRef)]
pub fn not_a_provider(&self, wired: Ty, parent: TraitRef) -> NotAProvider {
    NotAProvider {
        provider: self.print_ty(wired),
        provider_trait: self.trait_name(parent),
        fix: NotAProviderFix {
            adapters: self.wrapping_adapters(parent),
            provides: self.provided_components(parent),
            core: self.core_provider_hint(parent),
        },
    }
}

/// The cause that `lookup` is, which is dropped when it is a dead-end.
///
/// Postcondition: the cause is the one that [`delegate_leaf_shape`] gives the shape of, about the
/// owner and the key of `lookup`. The table of the context lacks a component or a path, that of a
/// provider an entry, and any other owner is a provider for other arguments or no provider.
///
/// A table without any entry that is neither the context nor part of the provider above it, such as
/// one that the context names by an associated type, reads as no provider too. That misses the
/// precondition of [`not_a_provider`], so its cause can name a fix of the provider above it.
///
/// [`delegate_leaf_shape`]: CanDecideDelegateLeaf::delegate_leaf_shape
/// [`not_a_provider`]: CanNameNotAProvider::not_a_provider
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

/// Recognizes a dead-end as a lookup whose shape no cause has.
#[cgp_impl(new RecognizeLookupWithoutShape)]
#[uses(CanReadUnmetLookup, CanDecideDelegateLeaf)]
#[use_type(HasTraitRefType.TraitRef, HasTyType.Ty)]
impl DeadEndLookupRecognizer {
    fn is_dead_end_lookup(&self, bound: TraitRef, context: Ty, parent: Option<TraitRef>) -> bool {
        self.unmet_lookup(bound, context, parent)
            .is_some_and(|lookup| self.delegate_leaf_shape(&lookup).is_none())
    }
}
