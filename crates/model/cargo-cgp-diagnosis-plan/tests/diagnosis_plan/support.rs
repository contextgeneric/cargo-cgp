//! A context that groups failures and words their classes, and builders for the values that the
//! tests construct by hand.

use cargo_cgp_cause::{
    AnswerNo, CanMergeCauses as _, CauseReconcilerComponent, FixClearer, FixClearerComponent,
    LeafTypeProviderComponent, LeaveUnchanged, UnimplementedProviderRecognizerComponent,
};
use cargo_cgp_diagnosis_plan::{
    FailureClassWorderComponent, GroupBySharedCause as _, WordBuilderStepFailure,
    WordConsumerFailure, WordDataOperationFailure, WordProviderFailure, WordWrapperFailure,
};
use cargo_cgp_fields::{Field, FieldFix, FieldIssue};
use cargo_cgp_leaf::{
    BuilderStepFailure, ConsumerFailure, DataOperationFailure, Leaf, ProviderFailure, RealLeaf,
    Resolved, ResolvedClass, WrapperFailure,
};
use cgp::core::component::UseDispatch;
use cgp::prelude::*;

/// A context that words no cause. It wires each class of failure to its shipped provider.
pub struct LeafCx;

/// Clears the facts of a field, the one kind of cause that these tests give any.
#[cgp_impl(new ClearFieldFacts)]
impl FixClearer<Leaf> {
    fn clear_fix(&self, cause: &mut Leaf) {
        if let Leaf::Field(field) = cause {
            field.fix = FieldFix::default();
        }
    }
}

delegate_components! {
    LeafCx {
        open { FailureClassWorderComponent };

        LeafTypeProviderComponent: UseType<Leaf>,
        FixClearerComponent: ClearFieldFacts,
        CauseReconcilerComponent: LeaveUnchanged,
        UnimplementedProviderRecognizerComponent: AnswerNo,

        @FailureClassWorderComponent.ProviderFailure: WordProviderFailure,
        @FailureClassWorderComponent.DataOperationFailure: WordDataOperationFailure,
        @FailureClassWorderComponent.BuilderStepFailure: WordBuilderStepFailure,
        @FailureClassWorderComponent.ConsumerFailure: WordConsumerFailure,
        @FailureClassWorderComponent.WrapperFailure: WordWrapperFailure,
        @FailureClassWorderComponent.ResolvedClass: UseDispatch,
    }
}

/// A node of a chain that ends at a [`Leaf`].
pub type ChainNode = cargo_cgp_cause::ChainNode<RealLeaf>;

/// A cause over [`Leaf`].
pub type Cause = cargo_cgp_cause::Cause<RealLeaf>;

/// The causes of a failure over [`Leaf`].
pub type Causes = cargo_cgp_cause::Causes<RealLeaf>;

/// `causes` folded into one set, one at a time.
pub fn causes_of(causes: impl IntoIterator<Item = Cause>) -> Causes {
    let mut merged = Causes::default();
    for cause in causes {
        LeafCx.add_cause(&mut merged, cause);
    }
    merged
}

/// The groups of the failures in `resolveds` that share a root cause.
pub fn group_by_shared_cause(resolveds: &[&Resolved]) -> Vec<Vec<usize>> {
    LeafCx.group_by_shared_cause(resolveds)
}

/// The leaf for `owner`'s `name` field, in the given state.
/// A missing field gets the usual fix: its struct derives `HasField` for its other fields, so
/// adding the field is confirmed, with no stated type.
pub fn field_leaf(name: &str, owner: &str, issue: FieldIssue) -> Leaf {
    let fix = FieldFix {
        confirmed: issue == FieldIssue::Missing,
        ..FieldFix::default()
    };
    Leaf::Field(Field {
        name: name.to_owned(),
        owner: owner.to_owned(),
        issue,
        fix,
    })
}
