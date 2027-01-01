//! A context over the causes of this domain alone, and shorter names for what the tests ask of it.

use cargo_cgp_bounds::{
    AbstractTypeBound, AssocTypeMismatch, Bound, BoundLeaf, DescribeAbstractTypeBound,
    DescribeAssocTypeMismatch, DescribeBound, DescribeUnboundedParameter, HelpAssocTypeMismatch,
    HelpBound, HelpUnboundedParameter, UnboundedParameter,
};
use cargo_cgp_cause::{
    CanDescribeCause as _, CanHelpCause as _, CauseDescriberComponent, CauseHelperComponent,
    DependencyTreeLeaf as _, LeafTypeProviderComponent, NoHelp, merge_helps,
};
use cgp::core::component::UseDispatch;
use cgp::prelude::*;

/// The leaf that the tests' context wires: a cause of this domain.
pub type Leaf = BoundLeaf;

/// A context that answers for the causes of this domain, each through its shipped provider.
pub struct DomainCx;

delegate_components! {
    DomainCx {
        open { CauseDescriberComponent, CauseHelperComponent };

        LeafTypeProviderComponent: UseType<BoundLeaf>,

        @CauseDescriberComponent.UnboundedParameter: DescribeUnboundedParameter,
        @CauseDescriberComponent.AssocTypeMismatch: DescribeAssocTypeMismatch,
        @CauseDescriberComponent.AbstractTypeBound: DescribeAbstractTypeBound,
        @CauseDescriberComponent.Bound: DescribeBound,
        @CauseDescriberComponent.BoundLeaf: UseDispatch,
        @CauseHelperComponent.UnboundedParameter: HelpUnboundedParameter,
        @CauseHelperComponent.AssocTypeMismatch: HelpAssocTypeMismatch,
        @CauseHelperComponent.AbstractTypeBound: NoHelp,
        @CauseHelperComponent.Bound: HelpBound,
        @CauseHelperComponent.BoundLeaf: UseDispatch,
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

/// The code of `leaf`.
pub fn cause_code(leaf: &Leaf) -> &'static str {
    DomainCx.cause_code(leaf)
}
