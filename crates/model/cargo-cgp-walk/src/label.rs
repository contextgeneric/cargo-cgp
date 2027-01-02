//! The question of what a requirement reads as on the way to a cause.

use cargo_cgp_cause::DepNode;
use cargo_cgp_facts::{HasObligationType, HasTyType};
use cgp::prelude::*;

/// Naming a requirement as a step to a cause.
#[cgp_component(ObligationLabeler)]
#[use_type(HasObligationType.Obligation, HasTyType.Ty)]
pub trait CanLabelObligation {
    /// The step that `obligation`, followed for `context`, reads as, or `None` when it says nothing
    /// to a reader. A consumer trait on `context` reads as one, a provider trait on a provider as
    /// that provider with the context that it serves, a look-up along a path as the path, and any
    /// other trait as a plain requirement on its type.
    ///
    /// These have no step:
    ///
    /// - A check of a provider, and a look-up in a table or in a namespace.
    /// - A provider trait on `context` itself, which only leads on to the provider of its entry.
    /// - A provider trait on a provider that the call leaves open.
    /// - A data operation on a list of fields or variants, by which it goes from one to the next.
    /// - A dispatch walk, whose step depends on the requirement that it leads to.
    ///
    /// Precondition: the lifetimes of both are erased, and the error that the walk is for names a
    /// type, so the compiler has worked out its shortest paths.
    fn label_obligation(&self, obligation: Obligation, context: Ty) -> Option<DepNode>;
}
