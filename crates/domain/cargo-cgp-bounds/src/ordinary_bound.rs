//! Naming the cause that an ordinary bound is.

use cargo_cgp_facts::HasTraitRefType;
use cgp::prelude::*;

use crate::{Bound, CanDecideDynBoundHint};

/// Printing a bound as the compiler does.
#[cgp_component(BoundPrinter)]
#[use_type(HasTraitRefType.TraitRef)]
pub trait CanPrintBound {
    /// The bound `bound` as the compiler's own messages print it, by the shortest paths, such as
    /// `f64: Eq`. An empty list of types reads as `Product![]` or `Sum![]` at any depth. A list
    /// with elements keeps the compiler's form, which the text passes over the whole message
    /// rewrite.
    ///
    /// Precondition: the error that the decision is on names a type, so the compiler has worked out
    /// its shortest paths.
    fn print_bound(&self, bound: TraitRef) -> String;

    /// The trait of `bound` with its arguments and without the type that it is on, such as
    /// `DynGreeter<App>`, printed as [`print_bound`](Self::print_bound) prints it and under the
    /// same precondition.
    fn print_bound_trait(&self, bound: TraitRef) -> String;
}

/// The cause that `bound`, which does not hold under the obligation `parent`, is itself.
///
/// Postcondition: the cause has the hint of [`dyn_bound_hint`] for its `help`.
///
/// Precondition: no other kind of cause describes `bound` more closely, and that of
/// [`CanPrintBound`].
///
/// [`dyn_bound_hint`]: CanDecideDynBoundHint::dyn_bound_hint
#[cgp_fn(CanNameOrdinaryBound)]
#[uses(CanPrintBound, CanDecideDynBoundHint)]
#[use_type(HasTraitRefType.TraitRef)]
pub fn ordinary_bound(&self, bound: TraitRef, parent: Option<TraitRef>) -> Bound {
    Bound {
        summary: self.print_bound(bound),
        fix: self.dyn_bound_hint(bound, parent),
    }
}
