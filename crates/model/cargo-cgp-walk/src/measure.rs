//! The questions of how large a requirement is, whether it has grown out of another one, and
//! whether the compiler gives up on it.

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

/// Comparing two requirements by what they are made of.
#[cgp_component(ObligationComparer)]
#[use_type(HasObligationType.Obligation)]
pub trait CanCompareObligations {
    /// Whether `later` holds the whole of `earlier`: some parts of `later` can be left out so that
    /// `earlier` remains, with each part inside the one that it was inside of. Both are of one
    /// trait, and each argument is held by the argument in its place.
    ///
    /// `CanShow<Vec<(u8,)>>` holds `CanShow<(u8,)>`, and `CanShow<(Vec<u8>, u8)>` holds
    /// `CanShow<(u8, u8)>`. `CanShow<(Tail, Vec<u8>)>` does not hold `CanShow<(List<Tail>, u8)>`,
    /// however large its second part is, since the first has lost `List`.
    ///
    /// Of any endless row of types, one holds an earlier one (Kruskal's tree theorem). So a lookup
    /// without an end shows itself by this sign, and one that uses something up need not.
    fn is_held_in(&self, earlier: Obligation, later: Obligation) -> bool;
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
