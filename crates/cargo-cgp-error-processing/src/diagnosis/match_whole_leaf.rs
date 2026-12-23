//! The operations on the `help` facts of a cause, and one question about it, for the whole
//! [`Leaf`], each through the one function that matches it.

use cgp::prelude::*;

use crate::diagnosis::cause::{
    CauseReconciler, CauseReconcilerComponent, FixClearer, FixClearerComponent, HasLeafType,
    StepOmitter, StepOmitterComponent, UnimplementedProviderRecognizer,
    UnimplementedProviderRecognizerComponent,
};
use crate::diagnosis::leaf::{Leaf, NotAProvider};

/// Answers each question about a [`Leaf`] but its wording by matching its variants.
pub struct MatchWholeLeaf;

#[cgp_impl(MatchWholeLeaf)]
impl FixClearer<Leaf> {
    fn clear_fix(&self, cause: &mut Leaf) {
        cause.clear_fix();
    }
}

#[cgp_impl(MatchWholeLeaf)]
#[use_type(HasLeafType.{Leaf = Leaf})]
impl CauseReconciler<Leaf> {
    fn reconcile_cause(&self, cause: &mut Leaf, other: Leaf) {
        cause.reconcile_fix(&other);
    }
}

#[cgp_impl(MatchWholeLeaf)]
impl StepOmitter<Leaf> {
    fn omit_step(&self, cause: &mut Leaf, step: &str) {
        cause.without_step(step);
    }
}

#[cgp_impl(MatchWholeLeaf)]
impl UnimplementedProviderRecognizer<Leaf> {
    fn is_unimplemented_provider(&self, cause: &Leaf, provider: &str) -> bool {
        matches!(cause, Leaf::NotAProvider(NotAProvider { provider: named, .. }) if named == provider)
    }
}
