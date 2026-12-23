//! The provider for a cause that an operation has nothing to change on.

use cgp::prelude::*;

use crate::diagnosis::cause::{
    CauseReconciler, CauseReconcilerComponent, FieldlessVariantNamer,
    FieldlessVariantNamerComponent, FixClearer, FixClearerComponent, HasLeafType, StepOmitter,
    StepOmitterComponent,
};

/// For a cause without the facts that an operation changes: leaves it as it is.
pub struct LeaveUnchanged;

#[cgp_impl(LeaveUnchanged)]
impl<Cause> FixClearer<Cause> {
    fn clear_fix(&self, _cause: &mut Cause) {}
}

#[cgp_impl(LeaveUnchanged)]
#[use_type(HasLeafType.Leaf)]
impl<Cause> CauseReconciler<Cause> {
    fn reconcile_cause(&self, _cause: &mut Cause, _other: Leaf) {}
}

#[cgp_impl(LeaveUnchanged)]
impl<Cause> StepOmitter<Cause> {
    fn omit_step(&self, _cause: &mut Cause, _step: &str) {}
}

#[cgp_impl(LeaveUnchanged)]
impl<Cause> FieldlessVariantNamer<Cause> {
    fn name_fieldless_variant(&self, _cause: &mut Cause, _variant: &str) {}
}
