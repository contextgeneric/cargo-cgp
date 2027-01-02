//! Merging two routes to a cause in what a component is wired to.

use cargo_cgp_cause::{
    CauseReconciler, CauseReconcilerComponent, HasLeafType, HoldsCause, keep_agreed,
};
use cgp::prelude::*;

use crate::NotAProvider;

/// Keeps what two routes to a type that is no provider agree on, and the impls with a wrong header
/// of both when each route has one. The component can take arguments, for which the type can have
/// an impl each.
#[cgp_impl(new ReconcileNotAProvider)]
#[use_type(HasLeafType.Leaf)]
impl CauseReconciler<NotAProvider>
where
    Leaf: HoldsCause<Symbol!("NotAProvider"), NotAProvider>,
{
    fn reconcile_cause(&self, cause: &mut NotAProvider, other: Leaf) {
        let Some(other) = other.into_cause(PhantomData::<Symbol!("NotAProvider")>) else {
            return;
        };
        let (mine, theirs) = (&mut cause.fix, &other.fix);
        keep_agreed(&mut mine.adapters, &theirs.adapters);
        keep_agreed(&mut mine.statement, &theirs.statement);
        keep_agreed(&mut mine.provides, &theirs.provides);
        keep_agreed(&mut mine.core, &theirs.core);
        if theirs.misdirected_impls.is_empty() {
            mine.misdirected_impls.clear();
        } else if !mine.misdirected_impls.is_empty() {
            for &place in &theirs.misdirected_impls {
                if !mine.misdirected_impls.contains(&place) {
                    mine.misdirected_impls.push(place);
                }
            }
        }
    }
}
