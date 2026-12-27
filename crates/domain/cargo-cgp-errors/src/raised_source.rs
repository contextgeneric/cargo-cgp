//! The questions of which source error a raiser takes, and of what the source implements.

use cargo_cgp_facts::{HasTraitRefType, HasTyType};
use cgp::prelude::*;

use crate::FormatTrait;

/// A source error with the raiser that takes it, over the context's types.
#[cgp_module(HasRaisedSourceType)]
#[use_type(HasTyType.Ty)]
pub mod raised_source_types {
    use super::HasTyType;

    /// The types of a source error's raiser.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct RaisedSource {
        /// The source error, with its lifetimes erased.
        pub source: Ty,
        /// The provider that raises it, with its lifetimes erased.
        pub raiser: Ty,
        /// The context that it is raised for, as the obligation has it.
        pub context: Ty,
    }
}

/// Reading a bound on the kind of a source error.
#[cgp_component(RaisedSourceReader)]
#[prefix(@cargo_cgp.errors in DefaultNamespace)]
#[use_type(HasTraitRefType.TraitRef, HasRaisedSourceType.RaisedSource)]
pub trait CanReadRaisedSource {
    /// The type that `bound` is on, with the provider and the context of `parent`, when `bound`
    /// asks for CGP's `ErrorImplKind` and `parent`, the obligation above it, for CGP's
    /// `ErrorRaiser`. `None` for any other pair of traits, also for a program's own trait of either
    /// name.
    fn raised_source(&self, bound: TraitRef, parent: TraitRef) -> Option<RaisedSource>;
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
