//! The operations on a cause for the whole [`Leaf`], each through the one function that matches it.

use cgp::prelude::*;

use crate::diagnosis::cause::{
    CauseDescriber, CauseDescriberComponent, CauseReconciler, CauseReconcilerComponent, FixClearer,
    FixClearerComponent, HasLeafType, StepOmitter, StepOmitterComponent,
    UnimplementedProviderRecognizer, UnimplementedProviderRecognizerComponent,
};
use crate::diagnosis::leaf::{Leaf, NotAProvider};
use crate::diagnosis::wording::{dependency_leaf_code, root_cause_lead};

/// Answers every question about a [`Leaf`] by matching its variants.
pub struct MatchWholeLeaf;

#[cgp_impl(MatchWholeLeaf)]
impl CauseDescriber<Leaf> {
    fn describe_cause(&self, cause: &Leaf) -> String {
        root_cause_lead(cause)
    }

    fn cause_code(&self, cause: &Leaf) -> &'static str {
        dependency_leaf_code(cause)
    }
}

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
