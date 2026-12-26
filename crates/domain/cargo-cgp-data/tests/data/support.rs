//! A context over the causes of this domain alone, and shorter names for what the tests ask of it.

use cargo_cgp_cause::{
    AnswerNo, CanHelpCause as _, CauseDescriberComponent, CauseHelperComponent,
    CauseReconcilerComponent, DepNode, DependencyTreeLeaf as _, FixClearerComponent,
    KeepAgreedField, LeafTypeProviderComponent, LeaveUnchanged, NoHelp, ResetField,
    StepOmitterComponent, Subject, UnimplementedProviderRecognizerComponent, merge_helps,
};
use cargo_cgp_data::{
    DataLeaf, DataTraitUnimplemented, DescribeDataTraitUnimplemented, DescribeFieldAlreadySet,
    DescribeFieldNotOptional, DescribeFieldsAreOptional, DescribeFieldsNotSet,
    DescribeMissingVariant, DescribePartialLacksDataTrait, DescribeVariantAlreadyExtracted,
    DescribeVariantTypeMismatch, DescribeVariantsNotExtracted, FieldAlreadySet, FieldNotOptional,
    FieldsAreOptional, FieldsNotSet, HelpDataTraitUnimplemented, HelpFieldAlreadySet,
    HelpFieldNotOptional, HelpFieldsNotSet, HelpMissingVariant, HelpPartialLacksDataTrait,
    MissingVariant, OmitUnsetFieldStep, PartialLacksDataTrait, VariantAlreadyExtracted,
    VariantTypeMismatch, VariantsNotExtracted,
};
use cgp::core::component::UseDispatch;
use cgp::prelude::*;

/// The leaf that the tests' context wires: a cause of this domain.
pub type Leaf = DataLeaf;

/// A context that answers for the causes of this domain, each through its shipped provider.
pub struct DomainCx;

delegate_components! {
    DomainCx {
        open {
            CauseDescriberComponent,
            CauseHelperComponent,
            FixClearerComponent,
            CauseReconcilerComponent,
            StepOmitterComponent,
        };

        LeafTypeProviderComponent: UseType<DataLeaf>,

        @CauseDescriberComponent.FieldAlreadySet: DescribeFieldAlreadySet,
        @CauseDescriberComponent.FieldsNotSet: DescribeFieldsNotSet,
        @CauseDescriberComponent.MissingVariant: DescribeMissingVariant,
        @CauseDescriberComponent.VariantAlreadyExtracted: DescribeVariantAlreadyExtracted,
        @CauseDescriberComponent.VariantsNotExtracted: DescribeVariantsNotExtracted,
        @CauseDescriberComponent.VariantTypeMismatch: DescribeVariantTypeMismatch,
        @CauseDescriberComponent.DataTraitUnimplemented: DescribeDataTraitUnimplemented,
        @CauseDescriberComponent.FieldNotOptional: DescribeFieldNotOptional,
        @CauseDescriberComponent.FieldsAreOptional: DescribeFieldsAreOptional,
        @CauseDescriberComponent.PartialLacksDataTrait: DescribePartialLacksDataTrait,
        @CauseDescriberComponent.DataLeaf: UseDispatch,
        @CauseHelperComponent.FieldAlreadySet: HelpFieldAlreadySet,
        @CauseHelperComponent.FieldsNotSet: HelpFieldsNotSet,
        @CauseHelperComponent.MissingVariant: HelpMissingVariant,
        @CauseHelperComponent.VariantAlreadyExtracted: NoHelp,
        @CauseHelperComponent.FieldsAreOptional: NoHelp,
        @CauseHelperComponent.VariantsNotExtracted: NoHelp,
        @CauseHelperComponent.VariantTypeMismatch: NoHelp,
        @CauseHelperComponent.DataTraitUnimplemented: HelpDataTraitUnimplemented,
        @CauseHelperComponent.FieldNotOptional: HelpFieldNotOptional,
        @CauseHelperComponent.PartialLacksDataTrait: HelpPartialLacksDataTrait,
        @CauseHelperComponent.DataLeaf: UseDispatch,
        @FixClearerComponent.FieldAlreadySet: ResetField<Symbol!("steps")>,
        @FixClearerComponent.FieldsNotSet: ResetField<Symbol!("steps")>,
        @FixClearerComponent.MissingVariant: ResetField<Symbol!("similar")>,
        @FixClearerComponent.DataTraitUnimplemented: ResetField<Symbol!("derive")>,
        @FixClearerComponent.FieldNotOptional: ResetField<Symbol!("convert")>,
        @FixClearerComponent.PartialLacksDataTrait: ResetField<Symbol!("replacement")>,
        @FixClearerComponent.[
            VariantAlreadyExtracted,
            FieldsAreOptional,
            VariantsNotExtracted,
            VariantTypeMismatch,
        ]: LeaveUnchanged,
        @FixClearerComponent.DataLeaf: UseDispatch,
        @CauseReconcilerComponent.FieldAlreadySet:
            KeepAgreedField<Symbol!("FieldAlreadySet"), Symbol!("steps")>,
        @CauseReconcilerComponent.FieldsNotSet:
            KeepAgreedField<Symbol!("FieldsNotSet"), Symbol!("steps")>,
        @CauseReconcilerComponent.MissingVariant:
            KeepAgreedField<Symbol!("MissingVariant"), Symbol!("similar")>,
        @CauseReconcilerComponent.DataTraitUnimplemented:
            KeepAgreedField<Symbol!("DataTraitUnimplemented"), Symbol!("derive")>,
        @CauseReconcilerComponent.FieldNotOptional:
            KeepAgreedField<Symbol!("FieldNotOptional"), Symbol!("convert")>,
        @CauseReconcilerComponent.PartialLacksDataTrait:
            KeepAgreedField<Symbol!("PartialLacksDataTrait"), Symbol!("replacement")>,
        @CauseReconcilerComponent.[
            VariantAlreadyExtracted,
            FieldsAreOptional,
            VariantsNotExtracted,
            VariantTypeMismatch,
        ]: LeaveUnchanged,
        @CauseReconcilerComponent.DataLeaf: UseDispatch,
        @StepOmitterComponent.FieldsNotSet: OmitUnsetFieldStep,
        @StepOmitterComponent.[
            FieldAlreadySet,
            MissingVariant,
            VariantAlreadyExtracted,
            FieldsAreOptional,
            VariantsNotExtracted,
            VariantTypeMismatch,
            DataTraitUnimplemented,
            FieldNotOptional,
            PartialLacksDataTrait,
        ]: LeaveUnchanged,
        @StepOmitterComponent.DataLeaf: UseDispatch,
        UnimplementedProviderRecognizerComponent: AnswerNo,
    }
}

/// A node of a chain that ends at a cause of this domain.
pub type ChainNode = cargo_cgp_cause::ChainNode<DomainCx>;

/// A cause with the chains that lead to it.
pub type Cause = cargo_cgp_cause::Cause<DomainCx>;

/// The entry of `leaf` in the dependency tree.
pub fn dependency_tree_leaf(leaf: &Leaf) -> String {
    DomainCx.dependency_tree_leaf(leaf)
}

/// The `help` messages of a block with `causes`.
pub fn fix_help_messages(causes: &[Cause]) -> Vec<String> {
    merge_helps(causes.iter().map(|cause| DomainCx.cause_helps(&cause.leaf)))
}

/// A cause with one path down to `leaf` (the terminal node is `leaf` itself).
pub fn one_path(leaf: Leaf, hops: Vec<ChainNode>) -> Cause {
    let mut path = hops;
    path.push(ChainNode::Leaf(leaf.clone()));
    Cause {
        leaf,
        paths: vec![path],
    }
}

/// A hop through an ordinary trait impl, `self_ty: trait_ref`.
pub fn trait_hop(trait_ref: &str, self_ty: &str) -> ChainNode {
    ChainNode::Hop(DepNode::Trait {
        trait_ref: trait_ref.to_owned(),
        subject: Subject::Type(self_ty.to_owned()),
    })
}
