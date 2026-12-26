//! The questions of how large a requirement is, and whether the compiler gives up on it.

use cargo_cgp_facts::HasObligationType;
use cgp::prelude::*;

/// Measuring a requirement.
#[cgp_component(ObligationMeasurer)]
#[use_type(HasObligationType.Obligation)]
pub trait CanMeasureObligation {
    /// How many types and constants `obligation` holds when it is written out in full, where a part
    /// that occurs twice counts twice, and a constant's type counts too. The largest number stands
    /// for any above it.
    fn written_size(&self, obligation: Obligation) -> usize;
}

/// Asking whether a requirement is one that the compiler gives up on.
#[cgp_component(OverflowChecker)]
#[use_type(HasObligationType.Obligation)]
pub trait CanCheckOverflow {
    /// Whether the trait solver reaches its limit before it knows whether `obligation` holds, as
    /// for one that leads to ever larger ones. `false` when something below `obligation` fails,
    /// since it does not hold then, however far the rest leads.
    ///
    /// Precondition: `obligation` holds no type that the program leaves open.
    fn overflows(&self, obligation: Obligation) -> bool;
}
