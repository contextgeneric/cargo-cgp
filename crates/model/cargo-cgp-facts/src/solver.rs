//! The questions of whether a requirement holds.

use cgp::prelude::*;

use crate::{HasDefIdType, HasObligationType};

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
