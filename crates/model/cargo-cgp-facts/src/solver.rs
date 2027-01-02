//! The questions of whether a requirement holds, and of what an associated type stands for.

use cgp::prelude::*;

use crate::{HasDefIdType, HasObligationType, HasTyType};

/// Checking a requirement where nothing is declared, as in a program's wiring.
#[cgp_component(HoldsChecker)]
#[use_type(HasObligationType.Obligation)]
pub trait CanCheckHolds {
    /// Whether the impls of the program, of its dependencies, and of the compiler itself satisfy
    /// `obligation`, without any bound to rely on. So a requirement on a type parameter does not
    /// hold, unless an impl covers every type.
    ///
    /// Lifetimes are left out of the answer: a requirement holds here also where an impl asks for
    /// one that the types do not have.
    fn holds(&self, obligation: Obligation) -> bool;
}

/// Checking a requirement where a definition's own bounds can be relied on.
#[cgp_component(HoldsUnderChecker)]
#[use_type(HasDefIdType.DefId, HasObligationType.Obligation)]
pub trait CanCheckHoldsUnder {
    /// Whether the impls and the bounds that `definition` declares satisfy `obligation`, which is
    /// written over the parameters of `definition`. The bounds of a method are its own and those of
    /// the impl or the trait around it.
    ///
    /// Lifetimes are left out of the answer, as [`CanCheckHolds`] leaves them out.
    fn holds_under(&self, obligation: Obligation, definition: DefId) -> bool;
}

/// Resolving an associated type.
#[cgp_component(ProjectionResolver)]
#[use_type(HasTyType.Ty)]
pub trait CanResolveProjection {
    /// The type that the associated type `ty`, such as `<App as HasErrorType>::Error`, stands for,
    /// or `None` when the program does not settle it, as for a type parameter or a type without an
    /// impl of the trait. Lifetimes are erased from the answer.
    ///
    /// A type that is no associated type stands for itself, with each associated type inside it
    /// resolved. It has no answer when the program does not settle one of those.
    fn resolve_projection(&self, ty: Ty) -> Option<Ty>;
}
