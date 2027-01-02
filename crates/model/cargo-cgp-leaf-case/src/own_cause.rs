//! The components of the causes that a requirement states by which bounds of its impl fail, rather
//! than by what it asks for.

use cargo_cgp_cause::HasLeafType;
use cargo_cgp_facts::{HasObligationType, HasTraitRefType, HasTyType};
use cgp::prelude::*;

/// Telling a requirement that is a cause itself, although an impl is there for it.
#[cgp_component(OwnCauseFinder)]
#[use_type(HasLeafType.Leaf, HasTraitRefType.TraitRef, HasObligationType.Obligation)]
pub trait CanFindOwnCause {
    /// The cause that `bound` states itself, where `failing` are the bounds of its impl that do not
    /// hold. `None` when the cause is to be looked for below them. The impl that asks for `bound`
    /// is the one of `parent`, which is `None` where the search starts at `bound`.
    ///
    /// Precondition: the error that the search is for names a type, so the compiler has worked out
    /// its shortest paths.
    fn own_cause(
        &self,
        bound: TraitRef,
        parent: Option<TraitRef>,
        failing: &[Obligation],
    ) -> Option<Leaf>;
}

/// Telling the cause of a requirement whose impl lacks nothing but a check of CGP's macros.
#[cgp_component(FailedCheckExplainer)]
#[use_type(HasLeafType.Leaf, HasTyType.Ty, HasObligationType.Obligation)]
pub trait CanExplainFailedCheck {
    /// The cause that `failing`, the bounds of an impl that do not hold, have on `context`. Each of
    /// them is a check that CGP's macros write beside the bound that it repeats. `None` when these
    /// checks say nothing about the program, and when `failing` is empty, as it is where an
    /// associated type alone keeps the impl from applying.
    ///
    /// Precondition: the lifetimes of `context` are erased, and that of
    /// [`own_cause`](CanFindOwnCause::own_cause).
    fn failed_check_cause(&self, failing: &[Obligation], context: Ty) -> Option<Leaf>;
}
