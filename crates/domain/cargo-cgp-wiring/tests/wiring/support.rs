//! A context over the causes of this domain alone, and shorter names for what the tests ask of it.

use cargo_cgp_cause::{
    CanHelpCause as _, CanNameFieldlessVariant as _, CauseDescriberComponent, CauseHelperComponent,
    DependencyTreeLeaf as _, FieldlessVariantNamerComponent, LeafTypeProviderComponent,
    LeaveUnchanged, merge_helps,
};
use cargo_cgp_wiring::{
    DescribeMissingDispatchEntry, DescribeMissingRedirectWiring, DescribeMissingWiring,
    HelpMissingDispatchEntry, HelpMissingRedirectWiring, HelpMissingWiring, MissingDispatchEntry,
    MissingRedirectWiring, MissingWiring, NameNilPayloadVariant, WiringLeaf,
};
use cgp::core::component::UseDispatch;
use cgp::prelude::*;

/// The leaf that the tests' context wires: a cause of this domain.
pub type Leaf = WiringLeaf;

/// A context that answers for the causes of this domain, each through its shipped provider.
pub struct DomainCx;

delegate_components! {
    DomainCx {
        open { CauseDescriberComponent, CauseHelperComponent, FieldlessVariantNamerComponent };

        LeafTypeProviderComponent: UseType<WiringLeaf>,

        @CauseDescriberComponent.MissingWiring: DescribeMissingWiring,
        @CauseDescriberComponent.MissingRedirectWiring: DescribeMissingRedirectWiring,
        @CauseDescriberComponent.MissingDispatchEntry: DescribeMissingDispatchEntry,
        @CauseDescriberComponent.WiringLeaf: UseDispatch,
        @CauseHelperComponent.MissingWiring: HelpMissingWiring,
        @CauseHelperComponent.MissingRedirectWiring: HelpMissingRedirectWiring,
        @CauseHelperComponent.MissingDispatchEntry: HelpMissingDispatchEntry,
        @CauseHelperComponent.WiringLeaf: UseDispatch,
        @FieldlessVariantNamerComponent.MissingRedirectWiring: NameNilPayloadVariant,
        @FieldlessVariantNamerComponent.[MissingWiring, MissingDispatchEntry]: LeaveUnchanged,
        @FieldlessVariantNamerComponent.WiringLeaf: UseDispatch,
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

/// Name `variant` as the fieldless variant that `leaf` is below.
pub fn below_fieldless_variant(leaf: &mut Leaf, variant: &str) {
    DomainCx.name_fieldless_variant(leaf, variant);
}
