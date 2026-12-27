//! Telling a cause's identity from its `help` facts.

use cgp::core::field::traits::{HasField, HasFieldMut};
use cgp::prelude::*;

use crate::HasLeafType;

/// Resetting the facts that a cause carries for its `help`s alone. What is left is the cause's
/// identity: two causes are the same cause exactly when their cleared forms are equal. A context
/// that wires an enum of causes to [`UseDispatch`](cgp::core::component::UseDispatch) clears the
/// payload of its variant.
///
/// Property: for all c, clearing c changes neither its sentence nor its code, and clearing it again
///   changes nothing.
#[cgp_component(FixClearer)]
#[prefix(@cargo_cgp.wording in DefaultNamespace)]
#[derive_dispatch]
pub trait CanClearFix<Cause> {
    /// Reset the `help` facts of `cause`.
    fn clear_fix(&self, #[dispatch] cause: &mut Cause);
}

/// For a cause whose `help` facts are the one field `Tag`: resets it to its default.
#[cgp_impl(new ResetField<Tag>)]
impl<Cause, Tag> FixClearer<Cause>
where
    Cause: HasFieldMut<Tag> + HasField<Tag, Value: Default>,
{
    fn clear_fix(&self, cause: &mut Cause) {
        *cause.get_field_mut(PhantomData) = Default::default();
    }
}

/// The identity of `leaf`: the leaf without the facts it carries for its `help`s. Two causes are
/// the same cause exactly when their identities are equal.
///
/// The identity holds every other field. A key that names only the *thing to fix*, such as a
/// field's name, would merge two leaves that name one thing on different owners into a cause whose
/// heading could name only the first of them. The whole identity still merges one leaf reached by
/// several paths, which is how a diamond survives to the renderer.
#[cgp_fn]
#[uses(HasLeafType<Leaf: Clone>, CanClearFix<Leaf>)]
#[use_type(HasLeafType.Leaf)]
pub fn cause_identity(&self, leaf: &Leaf) -> Leaf {
    let mut identity = leaf.clone();
    self.clear_fix(&mut identity);
    identity
}
