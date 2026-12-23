//! Merging two routes to a cause in a struct's field.

use cgp::prelude::*;

use crate::diagnosis::cause::{
    CauseReconciler, CauseReconcilerComponent, HasLeafType, HoldsCause, keep_agreed,
};
use crate::diagnosis::leaf::{CopiedFieldNotCopy, Field};

/// Keeps what two routes to a missing field agree on. Adding the field is confirmed only when both
/// confirm it.
#[cgp_impl(new ReconcileField)]
#[use_type(HasLeafType.Leaf)]
impl CauseReconciler<Field>
where
    Leaf: HoldsCause<Symbol!("Field"), Field>,
{
    fn reconcile_cause(&self, cause: &mut Field, other: Leaf) {
        let Some(other) = other.into_cause(PhantomData::<Symbol!("Field")>) else {
            return;
        };
        let (mine, theirs) = (&mut cause.fix, &other.fix);
        mine.confirmed &= theirs.confirmed;
        keep_agreed(&mut mine.ty, &theirs.ty);
        keep_agreed(&mut mine.similar, &theirs.similar);
        keep_agreed(&mut mine.index_tag, &theirs.index_tag);
    }
}

/// Offers the clone of a copied field only when both routes confirm it. The borrow follows from the
/// field's type, so both give the same one.
#[cgp_impl(new ReconcileCopiedFieldNotCopy)]
#[use_type(HasLeafType.Leaf)]
impl CauseReconciler<CopiedFieldNotCopy>
where
    Leaf: HoldsCause<Symbol!("CopiedFieldNotCopy"), CopiedFieldNotCopy>,
{
    fn reconcile_cause(&self, cause: &mut CopiedFieldNotCopy, other: Leaf) {
        let Some(other) = other.into_cause(PhantomData::<Symbol!("CopiedFieldNotCopy")>) else {
            return;
        };
        cause.fix.clone &= other.fix.clone;
    }
}
