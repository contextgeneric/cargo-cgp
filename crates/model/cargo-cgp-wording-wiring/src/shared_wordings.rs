//! How every shipped context answers the questions about a cause, and words each class of mistake
//! and of resolved failure.

use cargo_cgp_body_mistakes::{
    HelpLogFieldNotLogValue, HelpQuestionMarkOnForeignError, HelpUntypedRaise,
    HelpWrapForeignError, LogFieldNotLogValue, PlanLogFieldNotLogValue,
    PlanQuestionMarkOnForeignError, PlanUntypedRaise, PlanWrapForeignError,
    QuestionMarkOnForeignError, UntypedRaise, WrapForeignError,
};
use cargo_cgp_bounds::{
    AssocTypeMismatch, Bound, DescribeAssocTypeMismatch, DescribeBound, DescribeUnboundedParameter,
    HelpAssocTypeMismatch, HelpBound, HelpUnboundedParameter, UnboundedParameter,
};
use cargo_cgp_builder_mistakes::{
    CompositeStepOutOfOrder, HelpCompositeStepOutOfOrder, PlanCompositeStepOutOfOrder,
};
use cargo_cgp_cause::{
    AnswerNo, CauseDescriberComponent, CauseGrouperComponent, CauseHelperComponent,
    CauseReconcilerComponent, DataStateRecognizerComponent, FieldlessVariantNamerComponent,
    FixClearerComponent, IsDataState, KeepAgreedField, LeaveUnchanged, NeverGrouped, NoHelp,
    ResetField, StepOmitterComponent, UnimplementedProviderRecognizerComponent,
};
use cargo_cgp_check_tables::{
    CheckAtUnitParameters, CheckMistake, CheckOfNonComponent, DuplicateCheck, DuplicateCheckTrait,
    HelpCheckAtUnitParameters, HelpCheckOfNonComponent, HelpDuplicateCheck,
    HelpDuplicateCheckTrait, PlanCheckAtUnitParameters, PlanCheckOfNonComponent,
    PlanDuplicateCheck, PlanDuplicateCheckTrait,
};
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
use cargo_cgp_dispatch_overlaps::{
    AutoDispatchOverlap, HelpAutoDispatchOverlap, PlanAutoDispatchOverlap,
};
use cargo_cgp_entry_generics::{
    EntryMistake, EntryParametersNotInKey, GenericDefaultImpl, HelpEntryParametersNotInKey,
    HelpGenericDefaultImpl, HelpLoopKeyWithoutVariable, LoopKeyWithoutVariable,
    PlanEntryParametersNotInKey, PlanGenericDefaultImpl, PlanLoopKeyWithoutVariable,
};
use cargo_cgp_errors::{
    DescribeSourceWithoutErrorKind, HelpSourceWithoutErrorKind, ReconcileSourceWithoutErrorKind,
    SourceWithoutErrorKind,
};
use cargo_cgp_fields::{
    CopiedFieldNotCopy, DescribeCopiedFieldNotCopy, DescribeField, DescribeFieldTypeMismatch,
    DescribeUnderivedFields, Field, FieldTypeMismatch, GroupField, HelpCopiedFieldNotCopy,
    HelpField, HelpUnderivedFields, ReconcileCopiedFieldNotCopy, ReconcileField, UnderivedFields,
};
use cargo_cgp_getters::{GetterReturnsNonCopy, HelpGetterReturnsNonCopy, PlanGetterReturnsNonCopy};
use cargo_cgp_leaf::{
    BuilderStepFailure, ConsumerFailure, DataOperationFailure, Leaf, NameFieldlessVariantOfLeaf,
    OmitStepOfLeaf, ProviderFailure, RecognizeUnimplementedProviderOfLeaf, ResolvedClass,
    WrapperFailure,
};
use cargo_cgp_module_types::{
    HelpModuleTypeNotOpen, HelpModuleTypeWithoutContext, ModuleTypeNotOpen,
    ModuleTypeWithoutContext, PlanModuleTypeNotOpen, PlanModuleTypeWithoutContext,
};
use cargo_cgp_plan::{ClassHelperComponent, ClassPlannerComponent, NoClassHelp};
use cargo_cgp_providers::{
    DescribeNotAProvider, DescribeProviderForOtherArguments, DescribeWiringWithoutProviderFor,
    HelpNotAProvider, HelpWiringWithoutProviderFor, NotAProvider, ProviderForOtherArguments,
    RecognizeNotAProvider, ReconcileNotAProvider, WiringWithoutProviderFor,
};
use cargo_cgp_trait_misuse::{
    CgpImplMisuse, ConsumerTraitInProviderBound, ConsumerTraitInProviderImpl,
    HelpConsumerTraitInProviderBound, HelpConsumerTraitInProviderImpl, HelpNonCgpTraitInCgpImpl,
    HelpProviderImplWithoutMacro, HelpProviderTraitInUses, NonCgpTraitInCgpImpl,
    PlanConsumerTraitInProviderBound, PlanConsumerTraitInProviderImpl, PlanNonCgpTraitInCgpImpl,
    PlanProviderImplWithoutMacro, PlanProviderTraitInUses, ProviderImplWithoutMacro,
    ProviderTraitInUses,
};
use cargo_cgp_undeclared_requirements::{
    HelpUndeclaredRequirement, HelpUnimportedAbstractType, PlanUndeclaredRequirement,
    PlanUnimportedAbstractType, UndeclaredRequirement, UnimportedAbstractType,
};
use cargo_cgp_undeclared_traits::{
    HelpMissingUseProvider, HelpUndeclaredTrait, MissingUseProvider, PlanMissingUseProvider,
    PlanUndeclaredTrait, UndeclaredTrait,
};
use cargo_cgp_wiring::{
    DescribeMissingDispatchEntry, DescribeMissingRedirectWiring, DescribeMissingWiring,
    GroupMissingDispatchEntry, GroupMissingRedirectWiring, GroupMissingWiring,
    HelpMissingDispatchEntry, HelpMissingRedirectWiring, HelpMissingWiring, MissingDispatchEntry,
    MissingRedirectWiring, MissingWiring, NameNilPayloadVariant, ReconcileMissingRedirectWiring,
    ReconcileMissingWiring,
};
use cargo_cgp_wiring_conflicts::{
    DuplicateRedirect, DuplicateWiring, HelpOrphanConflict, HelpRedirectCollision,
    MultipleNamespaces, OrphanConflict, OverlappingWiring, PlanDuplicateRedirect,
    PlanDuplicateWiring, PlanMultipleNamespaces, PlanOrphanConflict, PlanOverlappingWiring,
    PlanRedirectCollision, RedirectCollision, WiringConflict,
};
use cargo_cgp_wiring_names::{
    CgpImplProviderNotDeclared, ComponentNotImported, ComponentNotInModule, ComponentPrivate,
    ConsumerTraitAsKey, DerivedComponentName, HelpCgpImplProviderNotDeclared,
    HelpComponentNotImported, HelpComponentNotInModule, HelpComponentPrivate,
    HelpConsumerTraitAsKey, HelpDerivedComponentName, HelpKeyNamesNoComponent, HelpMisspelledKey,
    HelpPathTypeNotDeclared, HelpProviderNotDeclared, KeyNamesNoComponent, MisspelledKey,
    PathTypeNotDeclared, PlanCgpImplProviderNotDeclared, PlanComponentNotImported,
    PlanComponentNotInModule, PlanComponentPrivate, PlanConsumerTraitAsKey,
    PlanDerivedComponentName, PlanKeyNamesNoComponent, PlanMisspelledKey, PlanPathTypeNotDeclared,
    PlanProviderNotDeclared, ProviderNotDeclared, UnresolvedWiringName,
};
use cgp::core::component::UseDispatch;
use cgp::prelude::*;

/// Answers each question about a cause through a provider for the cause's struct, and for a
/// [`Leaf`] through the one for the struct it holds. Three questions concern one kind of cause
/// alone, so a provider for the whole [`Leaf`] answers them, without an entry for each other kind.
/// The table words each class of mistake, and each class of a resolved failure, through a provider
/// for the class's struct. A context that joins `DefaultNamespace` wires all of it at the path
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
        @CauseHelperComponent.MissingDispatchEntry: HelpMissingDispatchEntry,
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
            ProviderForOtherArguments,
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
            Bound,
            VariantTypeMismatch,
            DataTraitUnimplemented,
            PayloadWithoutTrait,
            FieldlessVariant,
            SourceWithoutErrorKind,
        ]: AnswerNo,
        @DataStateRecognizerComponent.Leaf: UseDispatch,

        @ClassPlannerComponent.DuplicateWiring: PlanDuplicateWiring,
        @ClassPlannerComponent.OverlappingWiring: PlanOverlappingWiring,
        @ClassPlannerComponent.MultipleNamespaces: PlanMultipleNamespaces,
        @ClassPlannerComponent.RedirectCollision: PlanRedirectCollision,
        @ClassPlannerComponent.DuplicateRedirect: PlanDuplicateRedirect,
        @ClassPlannerComponent.OrphanConflict: PlanOrphanConflict,
        @ClassPlannerComponent.AutoDispatchOverlap: PlanAutoDispatchOverlap,
        @ClassPlannerComponent.DuplicateCheck: PlanDuplicateCheck,
        @ClassPlannerComponent.DuplicateCheckTrait: PlanDuplicateCheckTrait,
        @ClassPlannerComponent.CheckAtUnitParameters: PlanCheckAtUnitParameters,
        @ClassPlannerComponent.CheckOfNonComponent: PlanCheckOfNonComponent,
        @ClassPlannerComponent.LoopKeyWithoutVariable: PlanLoopKeyWithoutVariable,
        @ClassPlannerComponent.GenericDefaultImpl: PlanGenericDefaultImpl,
        @ClassPlannerComponent.EntryParametersNotInKey: PlanEntryParametersNotInKey,
        @ClassPlannerComponent.UndeclaredTrait: PlanUndeclaredTrait,
        @ClassPlannerComponent.CompositeStepOutOfOrder: PlanCompositeStepOutOfOrder,
        @ClassPlannerComponent.QuestionMarkOnForeignError: PlanQuestionMarkOnForeignError,
        @ClassPlannerComponent.UntypedRaise: PlanUntypedRaise,
        @ClassPlannerComponent.WrapForeignError: PlanWrapForeignError,
        @ClassPlannerComponent.LogFieldNotLogValue: PlanLogFieldNotLogValue,
        @ClassPlannerComponent.ModuleTypeNotOpen: PlanModuleTypeNotOpen,
        @ClassPlannerComponent.ModuleTypeWithoutContext: PlanModuleTypeWithoutContext,
        @ClassPlannerComponent.GetterReturnsNonCopy: PlanGetterReturnsNonCopy,
        @ClassPlannerComponent.MissingUseProvider: PlanMissingUseProvider,
        @ClassPlannerComponent.ConsumerTraitInProviderImpl: PlanConsumerTraitInProviderImpl,
        @ClassPlannerComponent.NonCgpTraitInCgpImpl: PlanNonCgpTraitInCgpImpl,
        @ClassPlannerComponent.ConsumerTraitInProviderBound: PlanConsumerTraitInProviderBound,
        @ClassPlannerComponent.ProviderTraitInUses: PlanProviderTraitInUses,
        @ClassPlannerComponent.ProviderImplWithoutMacro: PlanProviderImplWithoutMacro,
        @ClassPlannerComponent.UnimportedAbstractType: PlanUnimportedAbstractType,
        @ClassPlannerComponent.UndeclaredRequirement: PlanUndeclaredRequirement,
        @ClassPlannerComponent.ConsumerTraitAsKey: PlanConsumerTraitAsKey,
        @ClassPlannerComponent.ComponentNotImported: PlanComponentNotImported,
        @ClassPlannerComponent.ComponentNotInModule: PlanComponentNotInModule,
        @ClassPlannerComponent.ComponentPrivate: PlanComponentPrivate,
        @ClassPlannerComponent.DerivedComponentName: PlanDerivedComponentName,
        @ClassPlannerComponent.KeyNamesNoComponent: PlanKeyNamesNoComponent,
        @ClassPlannerComponent.MisspelledKey: PlanMisspelledKey,
        @ClassPlannerComponent.ProviderNotDeclared: PlanProviderNotDeclared,
        @ClassPlannerComponent.CgpImplProviderNotDeclared: PlanCgpImplProviderNotDeclared,
        @ClassPlannerComponent.PathTypeNotDeclared: PlanPathTypeNotDeclared,
        @ClassPlannerComponent.[
            WiringConflict,
            CheckMistake,
            EntryMistake,
            CgpImplMisuse,
            UnresolvedWiringName,
        ]: UseDispatch,

        @ClassHelperComponent.QuestionMarkOnForeignError: HelpQuestionMarkOnForeignError,
        @ClassHelperComponent.UntypedRaise: HelpUntypedRaise,
        @ClassHelperComponent.WrapForeignError: HelpWrapForeignError,
        @ClassHelperComponent.LogFieldNotLogValue: HelpLogFieldNotLogValue,
        @ClassHelperComponent.CompositeStepOutOfOrder: HelpCompositeStepOutOfOrder,
        @ClassHelperComponent.DuplicateCheck: HelpDuplicateCheck,
        @ClassHelperComponent.DuplicateCheckTrait: HelpDuplicateCheckTrait,
        @ClassHelperComponent.CheckAtUnitParameters: HelpCheckAtUnitParameters,
        @ClassHelperComponent.CheckOfNonComponent: HelpCheckOfNonComponent,
        @ClassHelperComponent.CheckMistake: UseDispatch,
        @ClassHelperComponent.AutoDispatchOverlap: HelpAutoDispatchOverlap,
        @ClassHelperComponent.LoopKeyWithoutVariable: HelpLoopKeyWithoutVariable,
        @ClassHelperComponent.GenericDefaultImpl: HelpGenericDefaultImpl,
        @ClassHelperComponent.EntryParametersNotInKey: HelpEntryParametersNotInKey,
        @ClassHelperComponent.EntryMistake: UseDispatch,
        @ClassHelperComponent.GetterReturnsNonCopy: HelpGetterReturnsNonCopy,
        @ClassHelperComponent.ModuleTypeNotOpen: HelpModuleTypeNotOpen,
        @ClassHelperComponent.ModuleTypeWithoutContext: HelpModuleTypeWithoutContext,
        @ClassHelperComponent.ConsumerTraitInProviderImpl: HelpConsumerTraitInProviderImpl,
        @ClassHelperComponent.NonCgpTraitInCgpImpl: HelpNonCgpTraitInCgpImpl,
        @ClassHelperComponent.ConsumerTraitInProviderBound: HelpConsumerTraitInProviderBound,
        @ClassHelperComponent.ProviderImplWithoutMacro: HelpProviderImplWithoutMacro,
        @ClassHelperComponent.ProviderTraitInUses: HelpProviderTraitInUses,
        @ClassHelperComponent.CgpImplMisuse: UseDispatch,
        @ClassHelperComponent.UndeclaredRequirement: HelpUndeclaredRequirement,
        @ClassHelperComponent.UnimportedAbstractType: HelpUnimportedAbstractType,
        @ClassHelperComponent.MissingUseProvider: HelpMissingUseProvider,
        @ClassHelperComponent.UndeclaredTrait: HelpUndeclaredTrait,
        @ClassHelperComponent.OrphanConflict: HelpOrphanConflict,
        @ClassHelperComponent.RedirectCollision: HelpRedirectCollision,
        @ClassHelperComponent.[
            DuplicateWiring,
            OverlappingWiring,
            MultipleNamespaces,
            DuplicateRedirect,
        ]: NoClassHelp,
        @ClassHelperComponent.WiringConflict: UseDispatch,
        @ClassHelperComponent.ConsumerTraitAsKey: HelpConsumerTraitAsKey,
        @ClassHelperComponent.ComponentNotImported: HelpComponentNotImported,
        @ClassHelperComponent.ComponentNotInModule: HelpComponentNotInModule,
        @ClassHelperComponent.ComponentPrivate: HelpComponentPrivate,
        @ClassHelperComponent.DerivedComponentName: HelpDerivedComponentName,
        @ClassHelperComponent.KeyNamesNoComponent: HelpKeyNamesNoComponent,
        @ClassHelperComponent.MisspelledKey: HelpMisspelledKey,
        @ClassHelperComponent.ProviderNotDeclared: HelpProviderNotDeclared,
        @ClassHelperComponent.CgpImplProviderNotDeclared: HelpCgpImplProviderNotDeclared,
        @ClassHelperComponent.PathTypeNotDeclared: HelpPathTypeNotDeclared,
        @ClassHelperComponent.UnresolvedWiringName: UseDispatch,

        @FailureClassWorderComponent.ProviderFailure: WordProviderFailure,
        @FailureClassWorderComponent.DataOperationFailure: WordDataOperationFailure,
        @FailureClassWorderComponent.BuilderStepFailure: WordBuilderStepFailure,
        @FailureClassWorderComponent.ConsumerFailure: WordConsumerFailure,
        @FailureClassWorderComponent.WrapperFailure: WordWrapperFailure,
        @FailureClassWorderComponent.ResolvedClass: UseDispatch,
    }
}
