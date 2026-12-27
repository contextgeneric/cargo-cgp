//! Merging two routes to one cause.

use cgp::core::field::traits::{HasField, HasFieldMut};
use cgp::prelude::*;

use crate::{HasLeafType, HoldsCause};

/// Folding the `help` facts of one cause that several routes reach. A `help` that rests on one
/// route's fact would not fix the other route. A context that wires an enum of causes to
/// [`UseDispatch`](cgp::core::component::UseDispatch) folds the payload of its variant.
#[cgp_component(CauseReconciler)]
#[prefix(@cargo_cgp.wording in DefaultNamespace)]
#[derive_dispatch]
#[use_type(HasLeafType.Leaf)]
pub trait CanReconcileCause<Cause> {
    /// Keep in `cause` the `help` facts on which `other`, the same cause reached another way,
    /// agrees.
    ///
    /// Precondition: `other` is the same cause as `cause`: their cleared forms are equal, as
    /// [`CanClearFix`](super::CanClearFix) gives them.
    /// Postcondition: a fact that names something, such as a near miss, a type, a builder's step
    /// list, or an error's formatting trait, stays only when both routes name the same one, and is
    /// empty otherwise. A fact that confirms something, such as that adding the field fixes the
    /// cause, that a field's type is `Clone`, or that a payload is local, holds only when both
    /// routes confirm it. A place in the program that explains the cause by a report of its own is
    /// kept from both routes, when each has one.
    fn reconcile_cause(&self, #[dispatch] cause: &mut Cause, other: Leaf);
}

/// Keep `mine` when `theirs` is the same, and empty it otherwise.
pub fn keep_agreed<Fact: Default + PartialEq>(mine: &mut Fact, theirs: &Fact) {
    if mine != theirs {
        *mine = Fact::default();
    }
}

/// For a cause whose `help` facts are the one field `Tag`, which names one fix: keeps it when both
/// routes give the same one. `Variant` is the cause's variant in the context's leaf.
#[cgp_impl(new KeepAgreedField<Variant, Tag>)]
#[use_type(HasLeafType.Leaf)]
impl<Cause, Variant, Tag> CauseReconciler<Cause>
where
    Leaf: HoldsCause<Variant, Cause>,
    Cause: HasFieldMut<Tag> + HasField<Tag, Value: Default + PartialEq>,
{
    fn reconcile_cause(&self, cause: &mut Cause, other: Leaf) {
        if let Some(other) = other.into_cause(PhantomData::<Variant>) {
            keep_agreed(
                cause.get_field_mut(PhantomData::<Tag>),
                other.get_field(PhantomData::<Tag>),
            );
        }
    }
}
