//! The questions of what a provider needs whose impl is written for the wrong trait.

use cargo_cgp_facts::{HasObligationType, HasProjectionMismatchType};
use cgp::prelude::*;

/// Reading the impl of a provider whose header names the consumer trait.
///
/// Such a provider has no impl of the provider trait. What its impl asks of the context is still
/// needed once the header is corrected, so what fails there is a mistake of its own.
#[cgp_component(MisdirectedImplReader)]
#[use_type(HasObligationType.Obligation, HasProjectionMismatchType.ProjectionMismatch)]
pub trait CanReadMisdirectedImpl {
    /// The trait bounds of such an impl for the context that `obligation` asks the provider to
    /// serve, in the order that
    /// [`CanReadImplObligations`](cargo_cgp_facts::CanReadImplObligations) gives. Their lifetimes
    /// are erased, also one of a context that is served over every lifetime, as
    /// `Inner: for<'a> Greeter<View<'a>>` asks.
    ///
    /// `None` unless `obligation` is a provider trait on a type that the program defines, and asks
    /// it to serve another type than itself. The type has no impl of that trait for any of its
    /// arguments, and exactly one `#[cgp_impl]` impl of the component's consumer trait that is
    /// generic over its context and over lifetimes alone. That impl is for the type with the
    /// arguments that `obligation` gives it. The arguments of the two traits are not compared, so
    /// an impl of `CanShow<u8>` answers for `CanShow<u16>` too.
    fn misdirected_obligations(&self, obligation: Obligation) -> Option<Vec<Obligation>>;

    /// An associated type that such an impl requires to be another type than it is, or `None` when
    /// there is none, or no such impl. Among several, it is the one that
    /// [`CanFindProjectionMismatch`](crate::CanFindProjectionMismatch) would choose. The lifetime
    /// of a context that is served over every one is erased here too.
    fn misdirected_mismatch(&self, obligation: Obligation) -> Option<ProjectionMismatch>;
}
