//! The questions of how large a requirement is, whether it has grown out of another one, and
//! whether the compiler leaves it without an answer.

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

/// Asking whether a requirement is one that the compiler leaves without an answer.
#[cgp_component(OverflowChecker)]
#[use_type(HasObligationType.Obligation)]
pub trait CanCheckOverflow {
    /// Whether the trait solver says neither that `obligation` holds nor that it does not. There
    /// are two reasons:
    ///
    /// - **Its limit:** it gives up, as on a requirement that leads to ever larger ones. The answer
    ///   is `false` when something below `obligation` fails, since it does not hold then, however
    ///   far the rest leads.
    /// - **A name that does not resolve:** the type of such a name can stand for any type. So a
    ///   table with such a key has two entries for each key that it wires, and none of them answers
    ///   a look-up of that key. The look-up of a key without an entry of its own holds there. The
    ///   provider of a key that the table wires is known all the same, by the entry that resolves.
    ///
    /// Precondition: `obligation` holds no type that the program leaves open.
    fn overflows(&self, obligation: Obligation) -> bool;
}
