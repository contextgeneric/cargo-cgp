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
    /// The one argument of `parent` that no impl of the provider accepts, with those that its impls
    /// take there. `None` when the provider has no impl of the trait for its own type, when every
    /// argument is accepted or several are not, and when `parent` holds a type that is not known.
    ///
    /// Each type prints as the compiler prints it by default. The answer takes the trait solver, so
    /// ask for it only where it decides something.
    fn provider_for_other_arguments(&self, parent: TraitRef) -> Option<ProviderForOtherArguments>;
}
