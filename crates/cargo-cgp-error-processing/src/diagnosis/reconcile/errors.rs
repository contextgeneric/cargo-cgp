//! Merging two routes to a cause in a source error.

use cgp::prelude::*;

use crate::diagnosis::cause::{
    CauseReconciler, CauseReconcilerComponent, HasLeafType, HoldsCause, keep_agreed,
};
use crate::diagnosis::leaf::SourceWithoutErrorKind;

/// Keeps what two routes to a source without an error kind agree on. The type is local only when
/// both confirm it.
#[cgp_impl(new ReconcileSourceWithoutErrorKind)]
#[use_type(HasLeafType.Leaf)]
impl CauseReconciler<SourceWithoutErrorKind>
where
    Leaf: HoldsCause<Symbol!("SourceWithoutErrorKind"), SourceWithoutErrorKind>,
{
    fn reconcile_cause(&self, cause: &mut SourceWithoutErrorKind, other: Leaf) {
        let Some(other) = other.into_cause(PhantomData::<Symbol!("SourceWithoutErrorKind")>) else {
            return;
        };
        let (mine, theirs) = (&mut cause.fix, &other.fix);
        mine.local &= theirs.local;
        keep_agreed(&mut mine.format, &theirs.format);
        keep_agreed(&mut mine.route, &theirs.route);
    }
}
