//! The question of which traits a method call can resolve through.

use cgp::prelude::*;

use crate::HasDefIdType;

/// What kind of trait a call resolves through, which decides the class its failure is headed with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallTrait {
    /// A CGP consumer trait (`[CGP-E001]`).
    Consumer,
    /// A `#[cgp_fn]` / `#[blanket_trait]` blanket trait (`[CGP-E003]`).
    Blanket,
}

/// Finding the traits that a method call can resolve through.
#[cgp_component(CallTraitFinder)]
#[use_type(HasDefIdType.DefId)]
pub trait CanFindCallTraits {
    /// The traits by which a value can have a method named `method`, each with the method that it
    /// declares and its kind: the consumer traits of components first, and then the blanket traits,
    /// as `#[cgp_fn]` writes them. Of each kind, the traits of this crate stand first, in the order
    /// of the source.
    ///
    /// Only a trait of CGP counts, in this crate or another, and only for a method with a receiver.
    /// So `into` has none, although an impl for every type gives it. A blanket trait of CGP's own
    /// crates, such as the cast `CanUpcast`, is left out too.
    fn call_traits(&self, method: &str) -> Vec<(DefId, DefId, CallTrait)>;
}
