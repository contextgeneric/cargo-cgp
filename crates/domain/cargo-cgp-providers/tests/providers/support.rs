//! A context over the causes of this domain alone, and shorter names for what the tests ask of it.

use cargo_cgp_cause::{
    AnswerNo, CanHelpCause as _, CauseDescriberComponent, CauseHelperComponent,
    CauseReconcilerComponent, DependencyTreeLeaf as _, FixClearerComponent, KeepAgreedField,
    LeafTypeProviderComponent, LeaveUnchanged, NoHelp, ResetField,
    UnimplementedProviderRecognizerComponent, merge_helps,
};
use cargo_cgp_providers::{
    DescribeNotAProvider, DescribeProviderForOtherArguments, DescribeWiringWithoutProviderFor,
    HelpNotAProvider, HelpWiringWithoutProviderFor, NotAProvider, ProviderForOtherArguments,
    ProviderLeaf, RecognizeNotAProvider, ReconcileNotAProvider, WiringWithoutProviderFor,
};
use cgp::core::component::UseDispatch;
use cgp::prelude::*;

/// The leaf that the tests' context wires: a cause of this domain.
pub type Leaf = ProviderLeaf;

/// A context that answers for the causes of this domain, each through its shipped provider.
pub struct DomainCx;

delegate_components! {
    DomainCx {
        open {
            CauseDescriberComponent,
            CauseHelperComponent,
            FixClearerComponent,
            CauseReconcilerComponent,
            UnimplementedProviderRecognizerComponent,
        };

        LeafTypeProviderComponent: UseType<ProviderLeaf>,

        @CauseDescriberComponent.NotAProvider: DescribeNotAProvider,
        @CauseDescriberComponent.ProviderForOtherArguments: DescribeProviderForOtherArguments,
        @CauseDescriberComponent.WiringWithoutProviderFor: DescribeWiringWithoutProviderFor,
        @CauseDescriberComponent.ProviderLeaf: UseDispatch,
        @CauseHelperComponent.NotAProvider: HelpNotAProvider,
        @CauseHelperComponent.ProviderForOtherArguments: NoHelp,
        @CauseHelperComponent.WiringWithoutProviderFor: HelpWiringWithoutProviderFor,
        @CauseHelperComponent.ProviderLeaf: UseDispatch,
        @FixClearerComponent.NotAProvider: ResetField<Symbol!("fix")>,
        @FixClearerComponent.WiringWithoutProviderFor: ResetField<Symbol!("delegate")>,
        @FixClearerComponent.ProviderForOtherArguments: LeaveUnchanged,
        @FixClearerComponent.ProviderLeaf: UseDispatch,
        @CauseReconcilerComponent.NotAProvider: ReconcileNotAProvider,
        @CauseReconcilerComponent.WiringWithoutProviderFor:
            KeepAgreedField<Symbol!("WiringWithoutProviderFor"), Symbol!("delegate")>,
        @CauseReconcilerComponent.ProviderForOtherArguments: LeaveUnchanged,
        @CauseReconcilerComponent.ProviderLeaf: UseDispatch,
        @UnimplementedProviderRecognizerComponent.NotAProvider: RecognizeNotAProvider,
        @UnimplementedProviderRecognizerComponent.[
            ProviderForOtherArguments,
            WiringWithoutProviderFor,
        ]: AnswerNo,
        @UnimplementedProviderRecognizerComponent.ProviderLeaf: UseDispatch,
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
