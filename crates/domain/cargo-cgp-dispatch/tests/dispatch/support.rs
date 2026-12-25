//! A context over the causes of this domain alone, and shorter names for what the tests ask of it.

use cargo_cgp_cause::{
    CanHelpCause as _, CauseDescriberComponent, CauseHelperComponent, DependencyTreeLeaf as _,
    LeafTypeProviderComponent, merge_helps,
};
use cargo_cgp_dispatch::{
    DescribeFieldlessVariant, DescribePayloadWithoutTrait, DispatchLeaf, FieldlessVariant,
    HelpFieldlessVariant, HelpPayloadWithoutTrait, PayloadWithoutTrait,
};
use cgp::core::component::UseDispatch;
use cgp::prelude::*;

/// The leaf that the tests' context wires: a cause of this domain.
pub type Leaf = DispatchLeaf;

/// A context that answers for the causes of this domain, each through its shipped provider.
pub struct DomainCx;

delegate_components! {
    DomainCx {
        open { CauseDescriberComponent, CauseHelperComponent };

        LeafTypeProviderComponent: UseType<DispatchLeaf>,

        @CauseDescriberComponent.PayloadWithoutTrait: DescribePayloadWithoutTrait,
        @CauseDescriberComponent.FieldlessVariant: DescribeFieldlessVariant,
        @CauseDescriberComponent.DispatchLeaf: UseDispatch,
        @CauseHelperComponent.PayloadWithoutTrait: HelpPayloadWithoutTrait,
        @CauseHelperComponent.FieldlessVariant: HelpFieldlessVariant,
        @CauseHelperComponent.DispatchLeaf: UseDispatch,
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
