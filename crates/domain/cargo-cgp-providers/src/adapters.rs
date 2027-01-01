//! Deciding which adapters make a wired type a provider of the trait that its place needs.

use cargo_cgp_facts::{CanReadComponentKey, CanRenderTy, HasDefIdType, HasTraitRefType, HasTyType};
use cgp::prelude::*;

use crate::{Adapter, CanReadProviderSlot, HasProviderSlotType, ProviderSlot};

/// How many adapters a `help` names at most.
const MAX_ADAPTERS: usize = 3;

/// Reading the adapters that a program can wrap a provider in.
#[cgp_component(AdapterReader)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanReadAdapters {
    /// The types that adapt another provider to the trait `provider_trait`, one for each impl of
    /// the trait that makes one, in the order of the impls.
    ///
    /// Such an impl is for a struct, enum, or union whose only argument is a type parameter, and
    /// bounds that parameter by a trait, as those for `Promote<P>` bound `P` by the trait to
    /// promote. `Sized` does not count. So `UseType<T>`, which only carries a type, is an adapter
    /// only to an abstract type with a bound, whose impl asks that bound of `T`.
    fn adapters_to(&self, provider_trait: DefId) -> Vec<DefId>;

    /// Whether `ty` is the type `adapter`, whatever its arguments are.
    fn is_adapted_by(&self, ty: Ty, adapter: DefId) -> bool;

    /// Whether `adapter` is CGP's `UseType`, which a `type` statement wires, and not a type of the
    /// program with that name.
    fn is_use_type(&self, adapter: DefId) -> bool;

    /// The type `adapter` with `provider` as its argument.
    ///
    /// Precondition: `adapter` comes from [`adapters_to`](Self::adapters_to).
    fn adapted(&self, adapter: DefId, provider: Ty) -> Ty;

    /// The path that a `use` at the root of the crate imports `adapter` by, or `None` when CGP's
    /// prelude exports it or the search finds no path, as
    /// [`CanFindImportPath`](cargo_cgp_facts::CanFindImportPath) tells.
    fn adapter_import(&self, adapter: DefId) -> Option<String>;
}

/// Confirming a provider for a place in the wiring.
#[cgp_component(SlotChecker)]
#[use_type(HasTyType.Ty, HasProviderSlotType.ProviderSlot)]
pub trait CanCheckSlot {
    /// Whether the impls of the program and its dependencies satisfy the slot's obligation once
    /// `provider` stands in place of the wired type, with every other argument as it is. Lifetimes
    /// are left out of the answer, as [`CanCheckHolds`](cargo_cgp_facts::CanCheckHolds) leaves them
    /// out.
    fn serves(&self, slot: &ProviderSlot, provider: Ty) -> bool;
}

/// The adapters that make the type that `parent` is on a provider of its trait, once they wrap it.
///
/// Postcondition: each is confirmed for the place that `parent` is about, and never by its name.
/// At most three are named, each once, in the order of the trait's impls. A type is not wrapped in
/// itself. None is named when the trait of `parent` is no provider trait, and when `parent`
/// holds a type that is not known.
///
/// Precondition: that of [`CanRenderTy`].
#[cgp_fn(CanFindWrappingAdapters)]
#[uses(
    CanReadProviderSlot,
    CanReadComponentKey,
    CanReadAdapters,
    CanCheckSlot,
    CanRenderTy
)]
#[use_type(
    HasDefIdType.DefId,
    HasTyType.Ty,
    HasTraitRefType.TraitRef,
    HasProviderSlotType.{open ProviderSlot},
)]
pub fn wrapping_adapters(&self, parent: TraitRef) -> Vec<Adapter> {
    let mut adapters: Vec<Adapter> = Vec::new();
    let slot: ProviderSlot = match self.provider_slot(parent) {
        Some(slot) if self.component_key_of(slot.provider_trait).is_some() => slot,
        _ => return adapters,
    };
    for adapter in self.adapters_to(slot.provider_trait) {
        if adapters.len() == MAX_ADAPTERS {
            break;
        }
        if self.is_adapted_by(slot.provider, adapter) {
            continue;
        }
        let candidate = self.adapted(adapter, slot.provider);
        if !self.serves(&slot, candidate) {
            continue;
        }
        let ty = self.render_ty(candidate);
        if adapters.iter().all(|named| named.ty != ty) {
            let import = self.adapter_import(adapter);
            adapters.push(Adapter { ty, import });
        }
    }
    adapters
}
