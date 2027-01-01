//! The questions of which source error a raiser takes, and of what the source implements.

use cargo_cgp_facts::{HasTraitRefType, HasTyType};
use cgp::prelude::*;

use crate::FormatTrait;

/// The raiser that takes a source error, over the context's types.
#[cgp_module(HasRaiserType)]
#[use_type(HasTyType.Ty)]
pub mod raiser_types {
    use super::HasTyType;

    /// A provider of CGP's `ErrorRaiser`, with the context that it raises for.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Raiser {
        /// The provider, with its lifetimes erased.
        pub provider: Ty,
        /// The context, as the obligation has it.
        pub context: Ty,
    }
}

/// Reading a bound on the kind of an error.
#[cgp_component(TypeWithoutKindFinder)]
#[prefix(@cargo_cgp.errors in DefaultNamespace)]
#[use_type(HasTyType.Ty, HasTraitRefType.TraitRef)]
pub trait CanFindTypeWithoutKind {
    /// The type that `bound` is on, with its lifetimes erased, when it asks for CGP's
    /// `ErrorImplKind`. `None` for any other trait, a program's own of that name included.
    ///
    /// The type lacks a kind only where `bound` does not hold, which this does not check.
    fn type_without_kind(&self, bound: TraitRef) -> Option<Ty>;
}

/// Reading the obligation of an error raiser.
#[cgp_component(RaiserReader)]
#[prefix(@cargo_cgp.errors in DefaultNamespace)]
#[use_type(HasTraitRefType.TraitRef, HasRaiserType.Raiser)]
pub trait CanReadRaiser {
    /// The provider and the context of `obligation`, when it asks for CGP's `ErrorRaiser`. `None`
    /// for any other trait, a program's own of that name included.
    fn raiser_of(&self, obligation: TraitRef) -> Option<Raiser>;
}

/// Checking how a source error can be formatted.
#[cgp_component(FormatChecker)]
#[prefix(@cargo_cgp.errors in DefaultNamespace)]
#[use_type(HasTyType.Ty)]
pub trait CanCheckFormat {
    /// Whether the impls of the program, of its dependencies, and of the compiler itself implement
    /// the trait `format` for `source`. A type parameter has no such impl, whatever bounds the
    /// program declares on it. Lifetimes are left out of the answer, so an impl for one lifetime
    /// alone counts.
    ///
    /// Precondition: `source` holds no lifetime that a `for<'a>` around it introduces.
    fn is_formatted_by(&self, source: Ty, format: FormatTrait) -> bool;
}
