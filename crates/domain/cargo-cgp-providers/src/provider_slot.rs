//! The place in a program's wiring that a type fills as a provider.

use cargo_cgp_facts::{HasDefIdType, HasTraitRefType, HasTyType};
use cgp::prelude::*;

/// A place in the wiring that needs a provider, over the context's types.
#[cgp_module(HasProviderSlotType)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty, HasTraitRefType.TraitRef)]
pub mod provider_slot_types {
    use super::{HasDefIdType, HasTraitRefType, HasTyType};

    /// An obligation `provider: ProviderTrait<Context, …>` in which every type is known, with its
    /// lifetimes erased.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct ProviderSlot {
        /// The obligation.
        pub obligation: TraitRef,
        /// Its trait, which is a provider trait where a component's wiring made the obligation.
        pub provider_trait: DefId,
        /// The type that is wired there.
        pub provider: Ty,
        /// The first type argument of the trait after the provider, which is the context in a
        /// provider trait. `None` when the trait takes no type.
        pub context: Option<Ty>,
    }
}

/// Reading an obligation as a place that needs a provider.
#[cgp_component(ProviderSlotReader)]
#[use_type(HasTraitRefType.TraitRef, HasProviderSlotType.ProviderSlot)]
pub trait CanReadProviderSlot {
    /// The place that `obligation` is about, with its lifetimes erased, or `None` when `obligation`
    /// holds a type that is not known: one that a call leaves open, a parameter, or an error. A fix
    /// that is confirmed there would be confirmed for a guess.
    ///
    /// An associated type counts as not known even where the program settles it, since the
    /// obligation then holds it in place of the type that it stands for. So does an `impl Trait`.
    fn provider_slot(&self, obligation: TraitRef) -> Option<ProviderSlot>;
}
