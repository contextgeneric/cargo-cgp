//! How every shipped context answers the questions about a cause, and words each class of mistake
//! and of resolved failure.

use cargo_cgp_bounds::{
    AbstractTypeBound, AssocTypeMismatch, Bound, DescribeAbstractTypeBound,
    DescribeAssocTypeMismatch, DescribeBound, DescribeUnboundedParameter, HelpAssocTypeMismatch,
    HelpBound, HelpUnboundedParameter, UnboundedParameter,
};
use cargo_cgp_cause::{
    AnswerNo, CauseDescriberComponent, CauseGrouperComponent, CauseHelperComponent,
    CauseReconcilerComponent, DataStateRecognizerComponent, FieldlessVariantNamerComponent,
    FixClearerComponent, IsDataState, KeepAgreedField, LeaveUnchanged, NeverGrouped, NoHelp,
    ResetField, StepOmitterComponent, UnimplementedProviderRecognizerComponent,
};
use cargo_cgp_check_tables::CheckMistake;
use cargo_cgp_data::{
    DataTraitUnimplemented, DescribeDataTraitUnimplemented, DescribeFieldAlreadySet,
    DescribeFieldNotOptional, DescribeFieldsAreOptional, DescribeFieldsNotSet,
    DescribeMissingVariant, DescribePartialLacksDataTrait, DescribeVariantAlreadyExtracted,
    DescribeVariantTypeMismatch, DescribeVariantsNotExtracted, FieldAlreadySet, FieldNotOptional,
    FieldsAreOptional, FieldsNotSet, GroupDataTraitUnimplemented, HelpDataTraitUnimplemented,
    HelpFieldAlreadySet, HelpFieldNotOptional, HelpFieldsNotSet, HelpMissingVariant,
    HelpPartialLacksDataTrait, MissingVariant, OmitUnsetFieldStep, PartialLacksDataTrait,
    VariantAlreadyExtracted, VariantTypeMismatch, VariantsNotExtracted,
};
use cargo_cgp_diagnosis_plan::{
    FailureClassWorderComponent, WordBuilderStepFailure, WordConsumerFailure,
    WordDataOperationFailure, WordProviderFailure, WordWrapperFailure,
};
use cargo_cgp_dispatch::{
    DescribeFieldlessVariant, DescribePayloadWithoutTrait, FieldlessVariant, GroupFieldlessVariant,
    GroupPayloadWithoutTrait, HelpFieldlessVariant, HelpPayloadWithoutTrait, PayloadWithoutTrait,
    ReconcilePayloadWithoutTrait,
};
use cargo_cgp_entry_generics::EntryMistake;
use cargo_cgp_errors::{
    DescribeSourceWithoutErrorKind, HelpSourceWithoutErrorKind, ReconcileSourceWithoutErrorKind,
    SourceWithoutErrorKind,
};
use cargo_cgp_fields::{
    CopiedFieldNotCopy, DescribeCopiedFieldNotCopy, DescribeField, DescribeFieldTypeMismatch,
    DescribeUnderivedFields, Field, FieldTypeMismatch, GroupField, HelpCopiedFieldNotCopy,
    HelpField, HelpUnderivedFields, ReconcileCopiedFieldNotCopy, ReconcileField, UnderivedFields,
};
use cargo_cgp_leaf::{
    BuilderStepFailure, ConsumerFailure, DataOperationFailure, Leaf, NameFieldlessVariantOfLeaf,
    OmitStepOfLeaf, ProviderFailure, RecognizeUnimplementedProviderOfLeaf, ResolvedClass,
    WrapperFailure,
};
use cargo_cgp_plan::{ClassHelperComponent, ClassPlannerComponent, NoClassHelp};
use cargo_cgp_providers::{
    DescribeNotAProvider, DescribeProviderForOtherArguments, DescribeWiringWithoutProviderFor,
    HelpNotAProvider, HelpWiringWithoutProviderFor, NotAProvider, ProviderForOtherArguments,
    RecognizeNotAProvider, ReconcileNotAProvider, WiringWithoutProviderFor,
};
use cargo_cgp_trait_misuse::CgpImplMisuse;
use cargo_cgp_wiring::{
    DescribeMissingDispatchEntry, DescribeMissingRedirectWiring, DescribeMissingWiring,
    GroupMissingDispatchEntry, GroupMissingRedirectWiring, GroupMissingWiring,
    HelpMissingRedirectWiring, HelpMissingWiring, MissingDispatchEntry, MissingRedirectWiring,
    MissingWiring, NameNilPayloadVariant, ReconcileMissingRedirectWiring, ReconcileMissingWiring,
};
use cargo_cgp_wiring_conflicts::{
    DuplicateRedirect, DuplicateWiring, MultipleNamespaces, OverlappingWiring, RedirectCollision,
    WiringConflict,
};
use cargo_cgp_wiring_names::UnresolvedWiringName;
use cgp::core::component::{DefaultImpls1, UseDispatch};
use cgp::prelude::*;

/// Answers each question about a cause through a provider for the cause's struct, and for a
/// [`Leaf`] through the one for the struct it holds. Three questions concern one kind of cause
/// alone, so a provider for the whole [`Leaf`] answers them, without an entry for each other kind.
/// A class of a resolved failure has a provider for its struct as well.
///
/// The providers of a class of mistake register themselves, with
/// `#[default_impl(Class in DefaultImpls1<ClassPlannerComponent>)]` on the one that plans it and
/// the same for [`ClassHelperComponent`] on the one that helps with it. So a new class needs an
/// entry here only when it never has a fix, or when it is an enum over other classes. A class that
/// is not registered fails the check of a context that reports it, as a type without that
/// `DefaultImpls1`.
///
/// A context that joins `DefaultNamespace` wires all of it at the path
/// `@cargo_cgp.wording`, and any other context delegates the components that it needs here.
pub struct SharedWordings;

delegate_components! {
    SharedWordings {
        open {
            CauseDescriberComponent,
            CauseHelperComponent,
            CauseGrouperComponent,
            FixClearerComponent,
            CauseReconcilerComponent,
            StepOmitterComponent,
            UnimplementedProviderRecognizerComponent,
            FieldlessVariantNamerComponent,
            DataStateRecognizerComponent,
            ClassPlannerComponent,
            ClassHelperComponent,
            FailureClassWorderComponent,
        };

        for <Class, Planner> in DefaultImpls1<ClassPlannerComponent> {
            @ClassPlannerComponent.Class: Planner,
        }

        for <Class, Helper> in DefaultImpls1<ClassHelperComponent> {
            @ClassHelperComponent.Class: Helper,
        }

        @CauseDescriberComponent.Field: DescribeField,
        @CauseDescriberComponent.FieldTypeMismatch: DescribeFieldTypeMismatch,
        @CauseDescriberComponent.UnderivedFields: DescribeUnderivedFields,
        @CauseDescriberComponent.CopiedFieldNotCopy: DescribeCopiedFieldNotCopy,
        @CauseDescriberComponent.MissingWiring: DescribeMissingWiring,
        @CauseDescriberComponent.MissingRedirectWiring: DescribeMissingRedirectWiring,
        @CauseDescriberComponent.MissingDispatchEntry: DescribeMissingDispatchEntry,
        @CauseDescriberComponent.NotAProvider: DescribeNotAProvider,
        @CauseDescriberComponent.ProviderForOtherArguments: DescribeProviderForOtherArguments,
        @CauseDescriberComponent.WiringWithoutProviderFor: DescribeWiringWithoutProviderFor,
        @CauseDescriberComponent.UnboundedParameter: DescribeUnboundedParameter,
        @CauseDescriberComponent.AssocTypeMismatch: DescribeAssocTypeMismatch,
        @CauseDescriberComponent.AbstractTypeBound: DescribeAbstractTypeBound,
        @CauseDescriberComponent.Bound: DescribeBound,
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
        @CauseDescriberComponent.PayloadWithoutTrait: DescribePayloadWithoutTrait,
        @CauseDescriberComponent.FieldlessVariant: DescribeFieldlessVariant,
        @CauseDescriberComponent.SourceWithoutErrorKind: DescribeSourceWithoutErrorKind,
        @CauseDescriberComponent.Leaf: UseDispatch,

        @CauseHelperComponent.Field: HelpField,
        @CauseHelperComponent.UnderivedFields: HelpUnderivedFields,
        @CauseHelperComponent.CopiedFieldNotCopy: HelpCopiedFieldNotCopy,
        @CauseHelperComponent.MissingWiring: HelpMissingWiring,
        @CauseHelperComponent.MissingRedirectWiring: HelpMissingRedirectWiring,
        @CauseHelperComponent.NotAProvider: HelpNotAProvider,
        @CauseHelperComponent.WiringWithoutProviderFor: HelpWiringWithoutProviderFor,
        @CauseHelperComponent.UnboundedParameter: HelpUnboundedParameter,
        @CauseHelperComponent.AssocTypeMismatch: HelpAssocTypeMismatch,
        @CauseHelperComponent.Bound: HelpBound,
        @CauseHelperComponent.FieldAlreadySet: HelpFieldAlreadySet,
        @CauseHelperComponent.FieldsNotSet: HelpFieldsNotSet,
        @CauseHelperComponent.MissingVariant: HelpMissingVariant,
        @CauseHelperComponent.DataTraitUnimplemented: HelpDataTraitUnimplemented,
        @CauseHelperComponent.FieldNotOptional: HelpFieldNotOptional,
        @CauseHelperComponent.PartialLacksDataTrait: HelpPartialLacksDataTrait,
        @CauseHelperComponent.PayloadWithoutTrait: HelpPayloadWithoutTrait,
        @CauseHelperComponent.FieldlessVariant: HelpFieldlessVariant,
        @CauseHelperComponent.SourceWithoutErrorKind: HelpSourceWithoutErrorKind,
        @CauseHelperComponent.[
            FieldTypeMismatch,
            MissingDispatchEntry,
            ProviderForOtherArguments,
            AbstractTypeBound,
            VariantAlreadyExtracted,
            FieldsAreOptional,
            VariantsNotExtracted,
            VariantTypeMismatch,
        ]: NoHelp,
        @CauseHelperComponent.Leaf: UseDispatch,

        @CauseGrouperComponent.Field: GroupField,
        @CauseGrouperComponent.MissingWiring: GroupMissingWiring,
        @CauseGrouperComponent.MissingRedirectWiring: GroupMissingRedirectWiring,
        @CauseGrouperComponent.MissingDispatchEntry: GroupMissingDispatchEntry,
        @CauseGrouperComponent.DataTraitUnimplemented: GroupDataTraitUnimplemented,
        @CauseGrouperComponent.PayloadWithoutTrait: GroupPayloadWithoutTrait,
        @CauseGrouperComponent.FieldlessVariant: GroupFieldlessVariant,
        @CauseGrouperComponent.[
            FieldTypeMismatch,
            UnderivedFields,
            CopiedFieldNotCopy,
            NotAProvider,
            ProviderForOtherArguments,
            WiringWithoutProviderFor,
            UnboundedParameter,
            AssocTypeMismatch,
            AbstractTypeBound,
            Bound,
            FieldAlreadySet,
            FieldsNotSet,
            MissingVariant,
            VariantAlreadyExtracted,
            VariantsNotExtracted,
            VariantTypeMismatch,
            FieldNotOptional,
            FieldsAreOptional,
            PartialLacksDataTrait,
            SourceWithoutErrorKind,
        ]: NeverGrouped,
        @CauseGrouperComponent.Leaf: UseDispatch,

        @FixClearerComponent.[
            Field,
            CopiedFieldNotCopy,
            MissingWiring,
            MissingRedirectWiring,
            NotAProvider,
            Bound,
            PayloadWithoutTrait,
            SourceWithoutErrorKind,
        ]: ResetField<Symbol!("fix")>,
        @FixClearerComponent.WiringWithoutProviderFor: ResetField<Symbol!("delegate")>,
        @FixClearerComponent.AssocTypeMismatch: ResetField<Symbol!("dispatch")>,
        @FixClearerComponent.[FieldAlreadySet, FieldsNotSet]: ResetField<Symbol!("steps")>,
        @FixClearerComponent.MissingVariant: ResetField<Symbol!("similar")>,
        @FixClearerComponent.DataTraitUnimplemented: ResetField<Symbol!("derive")>,
        @FixClearerComponent.FieldNotOptional: ResetField<Symbol!("convert")>,
        @FixClearerComponent.PartialLacksDataTrait: ResetField<Symbol!("replacement")>,
        @FixClearerComponent.[
            FieldTypeMismatch,
            UnderivedFields,
            MissingDispatchEntry,
            ProviderForOtherArguments,
            UnboundedParameter,
            AbstractTypeBound,
            VariantAlreadyExtracted,
            FieldsAreOptional,
            VariantsNotExtracted,
            VariantTypeMismatch,
            FieldlessVariant,
        ]: LeaveUnchanged,
        @FixClearerComponent.Leaf: UseDispatch,

        @CauseReconcilerComponent.Field: ReconcileField,
        @CauseReconcilerComponent.CopiedFieldNotCopy: ReconcileCopiedFieldNotCopy,
        @CauseReconcilerComponent.MissingWiring: ReconcileMissingWiring,
        @CauseReconcilerComponent.MissingRedirectWiring: ReconcileMissingRedirectWiring,
        @CauseReconcilerComponent.NotAProvider: ReconcileNotAProvider,
        @CauseReconcilerComponent.PayloadWithoutTrait: ReconcilePayloadWithoutTrait,
        @CauseReconcilerComponent.SourceWithoutErrorKind: ReconcileSourceWithoutErrorKind,
        @CauseReconcilerComponent.WiringWithoutProviderFor:
            KeepAgreedField<Symbol!("WiringWithoutProviderFor"), Symbol!("delegate")>,
        @CauseReconcilerComponent.AssocTypeMismatch:
            KeepAgreedField<Symbol!("AssocTypeMismatch"), Symbol!("dispatch")>,
        @CauseReconcilerComponent.Bound: KeepAgreedField<Symbol!("Bound"), Symbol!("fix")>,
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
            FieldTypeMismatch,
            UnderivedFields,
            MissingDispatchEntry,
            ProviderForOtherArguments,
            UnboundedParameter,
            AbstractTypeBound,
            VariantAlreadyExtracted,
            FieldsAreOptional,
            VariantsNotExtracted,
            VariantTypeMismatch,
            FieldlessVariant,
        ]: LeaveUnchanged,
        @CauseReconcilerComponent.Leaf: UseDispatch,

        @StepOmitterComponent.FieldsNotSet: OmitUnsetFieldStep,
        @StepOmitterComponent.Leaf: OmitStepOfLeaf,

        @UnimplementedProviderRecognizerComponent.NotAProvider: RecognizeNotAProvider,
        @UnimplementedProviderRecognizerComponent.Leaf: RecognizeUnimplementedProviderOfLeaf,

        @FieldlessVariantNamerComponent.MissingRedirectWiring: NameNilPayloadVariant,
        @FieldlessVariantNamerComponent.Leaf: NameFieldlessVariantOfLeaf,

        @DataStateRecognizerComponent.[
            Field,
            FieldAlreadySet,
            FieldsNotSet,
            MissingVariant,
            VariantAlreadyExtracted,
            FieldsAreOptional,
            VariantsNotExtracted,
            FieldNotOptional,
            PartialLacksDataTrait,
        ]: IsDataState,
        @DataStateRecognizerComponent.[
            FieldTypeMismatch,
            UnderivedFields,
            CopiedFieldNotCopy,
            MissingWiring,
            MissingRedirectWiring,
            MissingDispatchEntry,
            NotAProvider,
            ProviderForOtherArguments,
            WiringWithoutProviderFor,
            UnboundedParameter,
            AssocTypeMismatch,
            AbstractTypeBound,
            Bound,
            VariantTypeMismatch,
            DataTraitUnimplemented,
            PayloadWithoutTrait,
            FieldlessVariant,
            SourceWithoutErrorKind,
        ]: AnswerNo,
        @DataStateRecognizerComponent.Leaf: UseDispatch,

        // The classes that never have a fix, and the enums, which pass on to a variant's struct.
        @ClassHelperComponent.[
            DuplicateWiring,
            OverlappingWiring,
            MultipleNamespaces,
            RedirectCollision,
            DuplicateRedirect,
        ]: NoClassHelp,
        @[ClassPlannerComponent, ClassHelperComponent].[
            WiringConflict,
            CheckMistake,
            EntryMistake,
            CgpImplMisuse,
            UnresolvedWiringName,
        ]: UseDispatch,

        @FailureClassWorderComponent.ProviderFailure: WordProviderFailure,
        @FailureClassWorderComponent.DataOperationFailure: WordDataOperationFailure,
        @FailureClassWorderComponent.BuilderStepFailure: WordBuilderStepFailure,
        @FailureClassWorderComponent.ConsumerFailure: WordConsumerFailure,
        @FailureClassWorderComponent.WrapperFailure: WordWrapperFailure,
        @FailureClassWorderComponent.ResolvedClass: UseDispatch,
    }
}
