//! Merging two routes to a cause in a context's wiring.

use cargo_cgp_cause::{
    CauseReconciler, CauseReconcilerComponent, HasLeafType, HoldsCause, keep_agreed,
};
use cgp::prelude::*;

use crate::{MissingRedirectWiring, MissingWiring};

/// Keeps what two routes to a missing wiring agree on.
#[cgp_impl(new ReconcileMissingWiring)]
#[use_type(HasLeafType.Leaf)]
impl CauseReconciler<MissingWiring>
where
    Leaf: HoldsCause<Symbol!("MissingWiring"), MissingWiring>,
{
    fn reconcile_cause(&self, cause: &mut MissingWiring, other: Leaf) {
        let Some(other) = other.into_cause(PhantomData::<Symbol!("MissingWiring")>) else {
            return;
        };
        let (mine, theirs) = (&mut cause.fix, &other.fix);
        keep_agreed(&mut mine.similar, &theirs.similar);
        keep_agreed(&mut mine.routing, &theirs.routing);
        keep_agreed(&mut mine.statement, &theirs.statement);
    }
}

/// Keeps what two routes to a missing path agree on. Whether the path ends in `Nil` follows from
/// the path, so both give the same.
#[cgp_impl(new ReconcileMissingRedirectWiring)]
#[use_type(HasLeafType.Leaf)]
impl CauseReconciler<MissingRedirectWiring>
where
    Leaf: HoldsCause<Symbol!("MissingRedirectWiring"), MissingRedirectWiring>,
{
    fn reconcile_cause(&self, cause: &mut MissingRedirectWiring, other: Leaf) {
        let Some(other) = other.into_cause(PhantomData::<Symbol!("MissingRedirectWiring")>) else {
            return;
        };
        let (mine, theirs) = (&mut cause.fix, &other.fix);
        keep_agreed(&mut mine.similar, &theirs.similar);
        keep_agreed(&mut mine.nil_payload.variant, &theirs.nil_payload.variant);
        keep_agreed(&mut mine.statement, &theirs.statement);
    }
}
