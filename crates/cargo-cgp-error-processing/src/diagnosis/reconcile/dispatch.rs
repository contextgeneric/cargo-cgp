//! Merging two routes to a cause in the payload of a dispatched variant.

use cgp::prelude::*;

use crate::diagnosis::cause::{CauseReconciler, CauseReconcilerComponent, HasLeafType, HoldsCause};
use crate::diagnosis::leaf::PayloadWithoutTrait;

/// Takes a payload as local only when both routes confirm it.
#[cgp_impl(new ReconcilePayloadWithoutTrait)]
#[use_type(HasLeafType.Leaf)]
impl CauseReconciler<PayloadWithoutTrait>
where
    Leaf: HoldsCause<Symbol!("PayloadWithoutTrait"), PayloadWithoutTrait>,
{
    fn reconcile_cause(&self, cause: &mut PayloadWithoutTrait, other: Leaf) {
        let Some(other) = other.into_cause(PhantomData::<Symbol!("PayloadWithoutTrait")>) else {
            return;
        };
        cause.fix.local &= other.fix.local;
    }
}
