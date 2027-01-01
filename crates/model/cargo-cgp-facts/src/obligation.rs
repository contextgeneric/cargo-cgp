//! The questions of what an obligation asks for, and of what its impl asks for in turn.

use cgp::prelude::*;

use crate::{HasObligationType, HasTraitRefType};

/// Reading the trait that an obligation asks for.
#[cgp_component(TraitRefReader)]
#[use_type(HasObligationType.Obligation, HasTraitRefType.TraitRef)]
pub trait CanReadTraitRef {
    /// The trait that `obligation` asks for, with its arguments and the type that it is on.
    ///
    /// Postcondition: a lifetime that `obligation` is generic over, as
    /// `for<'a> App: CanRead<&'a str>` is, stands erased in the answer. So the answer can stand for
    /// an obligation again, and its types equal those of the requirements below it.
    fn trait_ref_of(&self, obligation: Obligation) -> TraitRef;
}

/// Asking for a bound as an obligation.
#[cgp_component(ObligationBuilder)]
#[use_type(HasObligationType.Obligation, HasTraitRefType.TraitRef)]
pub trait CanBuildObligation {
    /// The obligation that `bound` holds, with its lifetimes erased.
    ///
    /// Precondition: `bound` holds no lifetime that a `for<'a>` around it introduces, as no answer
    /// of [`CanReadTraitRef`] does.
    fn obligation_of(&self, bound: TraitRef) -> Obligation;
}

/// Reading what an obligation depends on.
#[cgp_component(ImplObligationReader)]
#[use_type(HasObligationType.Obligation)]
pub trait CanReadImplObligations {
    /// The trait bounds of the impl that `obligation` goes through, for the types that it has, or
    /// `None` when no impl is for them.
    ///
    /// The impl is found by its header, whether its bounds hold or not. One for a struct, a
    /// reference, or another type goes before one for a type parameter, as the impl of a provider
    /// goes before the one that a table delegates by.
    ///
    /// The bounds include those that the compiler adds, such as `Sized`, and leave out the
    /// constraint on an associated type, such as `Item = u8`. They stand in the order that the
    /// program wrote them, except that a bound with such a constraint can come before one without.
    ///
    /// Lifetimes are erased from the bounds, one that `obligation` is generic over included, and a
    /// bound stays generic over those of its own `for<'a>`. An associated type in one is resolved
    /// where the program settles it. A parameter of the impl that neither `obligation` nor the
    /// bounds settle stays open, as a type that no impl for a particular type fits.
    ///
    /// The bound on the provider that a wiring table gives for a key names that provider, also when
    /// another key of the table does not resolve and could stand for the same one. A bound names an
    /// abstract type that the table chooses in the same way. Each holds an error type when only
    /// such a key answers.
    fn impl_obligations(&self, obligation: Obligation) -> Option<Vec<Obligation>>;
}
