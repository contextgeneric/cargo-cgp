//! A context over the causes of this domain alone, and shorter names for what the tests ask of it.

use cargo_cgp_cause::{
    AnswerNo, CanHelpCause as _, CanMergeCauses as _, CauseDescriberComponent,
    CauseHelperComponent, CauseReconcilerComponent, DepNode, DependencyTreeLeaf as _,
    FixClearerComponent, LeafTypeProviderComponent, ResetField, Subject,
    UnimplementedProviderRecognizerComponent, merge_helps,
};
use cargo_cgp_errors::{
    DescribeSourceWithoutErrorKind, ErrorLeaf, HelpSourceWithoutErrorKind,
    ReconcileSourceWithoutErrorKind, SourceWithoutErrorKind,
};
use cgp::core::component::UseDispatch;
use cgp::prelude::*;

/// The leaf that the tests' context wires: a cause of this domain.
pub type Leaf = ErrorLeaf;

/// A context that answers for the causes of this domain, each through its shipped provider.
pub struct DomainCx;

delegate_components! {
    DomainCx {
        open {
            CauseDescriberComponent,
            CauseHelperComponent,
            FixClearerComponent,
            CauseReconcilerComponent,
        };

        LeafTypeProviderComponent: UseType<ErrorLeaf>,

        @CauseDescriberComponent.SourceWithoutErrorKind: DescribeSourceWithoutErrorKind,
        @CauseDescriberComponent.ErrorLeaf: UseDispatch,
        @CauseHelperComponent.SourceWithoutErrorKind: HelpSourceWithoutErrorKind,
        @CauseHelperComponent.ErrorLeaf: UseDispatch,
        @FixClearerComponent.SourceWithoutErrorKind: ResetField<Symbol!("fix")>,
        @FixClearerComponent.ErrorLeaf: UseDispatch,
        @CauseReconcilerComponent.SourceWithoutErrorKind: ReconcileSourceWithoutErrorKind,
        @CauseReconcilerComponent.ErrorLeaf: UseDispatch,
        UnimplementedProviderRecognizerComponent: AnswerNo,
    }
}

/// A node of a chain that ends at a cause of this domain.
pub type ChainNode = cargo_cgp_cause::ChainNode<DomainCx>;

/// A cause with the chains that lead to it.
pub type Cause = cargo_cgp_cause::Cause<DomainCx>;

/// A cause without a chain above it.
pub fn app_cause(leaf: Leaf) -> Cause {
    Cause {
        paths: vec![vec![ChainNode::Leaf(leaf.clone())]],
        leaf,
    }
}

/// The entry of `leaf` in the dependency tree.
pub fn dependency_tree_leaf(leaf: &Leaf) -> String {
    DomainCx.dependency_tree_leaf(leaf)
}

/// The `help` messages of a block with `causes`.
pub fn fix_help_messages(causes: &[Cause]) -> Vec<String> {
    merge_helps(causes.iter().map(|cause| DomainCx.cause_helps(&cause.leaf)))
}

/// A consumer-trait-impl hop node.
pub fn consumer(trait_ref: &str, context: &str) -> ChainNode {
    ChainNode::Hop(DepNode::Consumer {
        trait_ref: trait_ref.to_owned(),
        subject: Subject::Type(context.to_owned()),
        is_context: true,
    })
}

/// The `help`s of one cause reached by two routes, one ending at each of `leaves`.
pub fn helps_of_two_routes(leaves: [Leaf; 2]) -> Vec<String> {
    let [first, second] = leaves;
    let causes = DomainCx.from_sub_chains([
        (first, vec![consumer("CanRun", "App")]),
        (second, vec![consumer("CanWalk", "App")]),
    ]);
    assert_eq!(causes.len(), 1, "the two routes are one cause");
    fix_help_messages(&causes)
}
