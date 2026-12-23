//! Merging two routes to one cause.

use cgp::prelude::*;

use crate::diagnosis::cause::HasLeafType;

/// Folding the `help` facts of one cause that several routes reach.
#[cgp_component(CauseReconciler)]
#[use_type(HasLeafType.Leaf)]
pub trait CanReconcileCause<Cause> {
    /// Keep in `cause` the `help` facts on which `other`, the same cause reached another way,
    /// agrees.
    ///
    /// Precondition: `other` is the same cause as `cause`: their cleared forms are equal, as
    /// [`CanClearFix`](super::CanClearFix) gives them.
    fn reconcile_cause(&self, cause: &mut Cause, other: Leaf);
}
