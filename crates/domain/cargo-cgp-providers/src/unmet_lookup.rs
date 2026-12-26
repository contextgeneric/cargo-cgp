//! What the decision on an unmet lookup asks of the compiler.

use cargo_cgp_facts::{HasDefIdType, HasTraitRefType, HasTyType};
use cgp::prelude::*;

use crate::ProviderForOtherArguments;

/// A lookup in a wiring table that finds no entry, over the context's types.
#[cgp_module(HasUnmetLookupType)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty, HasTraitRefType.TraitRef)]
pub mod unmet_lookup_types {
    use super::{HasDefIdType, HasTraitRefType, HasTyType};

    /// An obligation `owner: DelegateComponent<key>` that does not hold.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct UnmetLookup {
        /// The trait `DelegateComponent`.
        pub lookup_trait: DefId,
        /// The type whose table the lookup reads, with its lifetimes erased.
        pub owner: Ty,
        /// The key that the lookup reads: a component's marker, a path, or a type to dispatch on.
        pub key: Ty,
        /// The context that the failure is about, with its lifetimes erased.
        pub context: Ty,
        /// The obligation directly above the lookup, which only a lookup that nothing asked for
        /// lacks.
        pub parent: Option<TraitRef>,
    }
}

/// Reading a bound as a lookup in a wiring table.
#[cgp_component(UnmetLookupReader)]
#[use_type(HasTraitRefType.TraitRef, HasTyType.Ty, HasUnmetLookupType.UnmetLookup)]
pub trait CanReadUnmetLookup {
    /// The lookup that `bound` makes when its trait is `DelegateComponent`, for a failure that is
    /// about `context` and under the obligation `parent`. `None` for any other trait.
    ///
    /// Precondition: the lifetimes of `context` are erased.
    fn unmet_lookup(
        &self,
        bound: TraitRef,
        context: Ty,
        parent: Option<TraitRef>,
    ) -> Option<UnmetLookup>;
}

/// Naming the trait of an obligation.
#[cgp_component(TraitNamer)]
#[use_type(HasTraitRefType.TraitRef)]
pub trait CanNameTrait {
    /// The name of the trait of `obligation` as its declaration writes it, without its path and its
    /// arguments, also where `obligation` holds a type that is not known.
    fn trait_name(&self, obligation: TraitRef) -> String;
}

/// Recognizing a lookup that the compiler tried only because a provider's own impl did not match.
#[cgp_component(BlanketDeadEndRecognizer)]
#[use_type(HasTyType.Ty, HasTraitRefType.TraitRef)]
pub trait CanRecognizeBlanketDeadEnd {
    /// Whether `parent`, the obligation above a lookup on `owner`, is on `owner` itself, and
    /// `owner` has an impl of `parent`'s trait of its own. The lookup then comes from the blanket
    /// impl that forwards a provider trait to a table, which the compiler tried because the
    /// provider's own impl does not match `parent`.
    ///
    /// Precondition: the lifetimes of `owner` are erased.
    fn is_blanket_dead_end(&self, owner: Ty, parent: TraitRef) -> bool;
}

/// Recognizing a lookup in a table that a provider takes as a parameter.
#[cgp_component(DispatchLookupRecognizer)]
#[use_type(HasTyType.Ty, HasTraitRefType.TraitRef)]
pub trait CanRecognizeDispatchLookup {
    /// Whether `owner` stands inside the type that `parent` is on, as `Table` does in
    /// `UseDelegate<Table>`, and is not that type itself. A table without any entry counts too.
    ///
    /// Precondition: the lifetimes of `owner` are erased.
    fn is_dispatch_lookup(&self, owner: Ty, parent: TraitRef) -> bool;
}

/// Finding the arguments for which a provider implements its trait, when they are not the wanted
/// ones.
#[cgp_component(OtherArgumentsFinder)]
#[use_type(HasTraitRefType.TraitRef)]
pub trait CanFindOtherArguments {
    /// The one type argument of `parent` that no impl of the provider accepts, with those that its
    /// impls take there. Each argument is judged on its own, so one impl may accept the first and
    /// another the second. An associated type in the header of an impl counts as the type that it
    /// stands for. Where a parameter decides it that the argument itself does not settle, as in
    /// `Self::Value`, the impl accepts any type there, so a mismatch is not found.
    ///
    /// `None` when the trait of `parent` is no provider trait, when the provider has no impl of it
    /// for its own type, when every argument is accepted or several are not, and when `parent`
    /// holds a type that is not known.
    ///
    /// A type prints as the compiler prints it by default, except that CGP's type-level lists read
    /// as the macros that write them, such as `Product![String, u8]`, and that an impl's own type
    /// parameter reads as `_`. The answer takes the trait solver, so ask for it only where it
    /// decides something.
    fn provider_for_other_arguments(&self, parent: TraitRef) -> Option<ProviderForOtherArguments>;
}
