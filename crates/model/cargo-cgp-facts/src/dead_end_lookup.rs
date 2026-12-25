//! The question of whether a failed lookup in a wiring table is a cause of its own.

use cgp::prelude::*;

use crate::{HasTraitRefType, HasTyType};

/// Telling a failed lookup that only follows from another failure.
#[cgp_component(DeadEndLookupRecognizer)]
#[use_type(HasTraitRefType.TraitRef, HasTyType.Ty)]
pub trait CanRecognizeDeadEndLookup {
    /// Whether `bound` is a lookup in a wiring table that is no cause of the failure, when it does
    /// not hold for `context`, under the obligation `parent`. The compiler tried such a lookup only
    /// because the impl of a provider did not match `parent`, and no one argument explains why. A
    /// lookup in another table than that of `context` is one as well when it has no `parent`.
    ///
    /// A bound that looks nothing up in a table is no such lookup. A decision on an associated type
    /// of a lookup asks here, since a type that such a lookup gives is no cause either.
    ///
    /// Precondition: the lifetimes of `context` are erased.
    fn is_dead_end_lookup(&self, bound: TraitRef, context: Ty, parent: Option<TraitRef>) -> bool;
}
