//! How every shipped context answers the questions about a cause, and words each class of mistake
//! and of resolved failure.

use cargo_cgp_bounds::{
    AssocTypeMismatch, Bound, DescribeAssocTypeMismatch, DescribeBound, DescribeUnboundedParameter,
    HelpAssocTypeMismatch, HelpBound, HelpUnboundedParameter, UnboundedParameter,
};
use cargo_cgp_cause::{
    AnswerNo, CauseDescriberComponent, CauseHelperComponent, CauseReconcilerComponent,
    DataStateRecognizerComponent, FieldlessVariantNamerComponent, FixClearerComponent, IsDataState,
    KeepAgreedField, LeaveUnchanged, NoHelp, ResetField, StepOmitterComponent,
    UnimplementedProviderRecognizerComponent,
};
use cargo_cgp_data::{
    DataTraitUnimplemented, DescribeDataTraitUnimplemented, DescribeFieldAlreadySet,
    DescribeFieldNotOptional, DescribeFieldsNotSet, DescribeMissingVariant,
    DescribePartialLacksDataTrait, DescribeVariantAlreadyExtracted, DescribeVariantTypeMismatch,
    DescribeVariantsNotExtracted, FieldAlreadySet, FieldNotOptional, FieldsNotSet,
    HelpDataTraitUnimplemented, HelpFieldAlreadySet, HelpFieldNotOptional, HelpFieldsNotSet,
    HelpMissingVariant, HelpPartialLacksDataTrait, MissingVariant, OmitUnsetFieldStep,
    PartialLacksDataTrait, VariantAlreadyExtracted, VariantTypeMismatch, VariantsNotExtracted,
};
use cargo_cgp_dispatch::{
    DescribeFieldlessVariant, DescribePayloadWithoutTrait, FieldlessVariant, HelpFieldlessVariant,
    HelpPayloadWithoutTrait, PayloadWithoutTrait, ReconcilePayloadWithoutTrait,
};
use cargo_cgp_fields::{
    CopiedFieldNotCopy, DescribeCopiedFieldNotCopy, DescribeField, DescribeFieldTypeMismatch,
    DescribeUnderivedFields, Field, FieldTypeMismatch, HelpCopiedFieldNotCopy, HelpField,
    HelpUnderivedFields, ReconcileCopiedFieldNotCopy, ReconcileField, UnderivedFields,
};
use cargo_cgp_plan::ClassPlannerComponent;
use cargo_cgp_providers::{
    DescribeNotAProvider, DescribeProviderForOtherArguments, DescribeWiringWithoutProviderFor,
    HelpNotAProvider, HelpWiringWithoutProviderFor, NotAProvider, ProviderForOtherArguments,
    RecognizeNotAProvider, ReconcileNotAProvider, WiringWithoutProviderFor,
};
use cargo_cgp_wiring::{
    DescribeMissingDispatchEntry, DescribeMissingRedirectWiring, DescribeMissingWiring,
    HelpMissingDispatchEntry, HelpMissingRedirectWiring, HelpMissingWiring, MissingDispatchEntry,
    MissingRedirectWiring, MissingWiring, NameNilPayloadVariant, ReconcileMissingRedirectWiring,
    ReconcileMissingWiring,
};
use cgp::core::component::UseDispatch;
use cgp::prelude::*;

use crate::diagnosis::auto_dispatch_overlap::{AutoDispatchOverlap, PlanAutoDispatchOverlap};
use crate::diagnosis::body_mistake::{
    LogFieldNotLogValue, PlanLogFieldNotLogValue, PlanQuestionMarkOnForeignError, PlanUntypedRaise,
    PlanWrapForeignError, QuestionMarkOnForeignError, UntypedRaise, WrapForeignError,
};
use crate::diagnosis::cgp_impl_misuse::{
    CgpImplMisuse, ConsumerTraitInProviderBound, ConsumerTraitInProviderImpl, NonCgpTraitInCgpImpl,
    PlanConsumerTraitInProviderBound, PlanConsumerTraitInProviderImpl, PlanNonCgpTraitInCgpImpl,
};
use crate::diagnosis::check_tables::{
    CheckAtUnitParameters, CheckMistake, DuplicateCheck, DuplicateCheckTrait,
    PlanCheckAtUnitParameters, PlanDuplicateCheck, PlanDuplicateCheckTrait,
};
use crate::diagnosis::describe::DescribeSourceWithoutErrorKind;
use crate::diagnosis::entry_generics::{
    EntryMistake, EntryParametersNotInKey, GenericDefaultImpl, LoopKeyWithoutVariable,
    PlanEntryParametersNotInKey, PlanGenericDefaultImpl, PlanLoopKeyWithoutVariable,
};
use crate::diagnosis::getter_copy::{GetterReturnsNonCopy, PlanGetterReturnsNonCopy};
use crate::diagnosis::help::HelpSourceWithoutErrorKind;
use crate::diagnosis::leaf::{Leaf, SourceWithoutErrorKind};
use crate::diagnosis::macro_less_provider::{
    PlanProviderImplWithoutMacro, ProviderImplWithoutMacro,
};
use crate::diagnosis::missing_use_provider::{MissingUseProvider, PlanMissingUseProvider};
use crate::diagnosis::orphan::{OrphanConflict, PlanOrphanConflict};
use crate::diagnosis::provider_trait_in_uses::{PlanProviderTraitInUses, ProviderTraitInUses};
use crate::diagnosis::reconcile::ReconcileSourceWithoutErrorKind;
use crate::diagnosis::requirement::{PlanUndeclaredRequirement, UndeclaredRequirement};
use crate::diagnosis::resolved::{
    BuilderStepFailure, ConsumerFailure, DataOperationFailure, ProviderFailure, ResolvedClass,
    WrapperFailure,
};
use crate::diagnosis::undeclared::{
    CompositeStepOutOfOrder, PlanCompositeStepOutOfOrder, PlanUndeclaredTrait, UndeclaredTrait,
};
use crate::diagnosis::unimported::{PlanUnimportedAbstractType, UnimportedAbstractType};
use crate::diagnosis::wiring::{
    DuplicateRedirect, DuplicateWiring, MultipleNamespaces, OverlappingWiring,
    PlanDuplicateRedirect, PlanDuplicateWiring, PlanMultipleNamespaces, PlanOverlappingWiring,
    PlanRedirectCollision, RedirectCollision, WiringConflict,
};
use crate::diagnosis::wiring_name::{
    CgpImplProviderNotDeclared, ComponentNotImported, ComponentNotInModule, ConsumerTraitAsKey,
    DerivedComponentName, KeyNamesNoComponent, PathTypeNotDeclared, PlanCgpImplProviderNotDeclared,
    PlanComponentNotImported, PlanComponentNotInModule, PlanConsumerTraitAsKey,
    PlanDerivedComponentName, PlanKeyNamesNoComponent, PlanPathTypeNotDeclared,
    PlanProviderNotDeclared, ProviderNotDeclared, UnresolvedWiringName,
};
use crate::diagnosis::wording::{
    FailureClassWorderComponent, WordBuilderStepFailure, WordConsumerFailure,
    WordDataOperationFailure, WordProviderFailure, WordWrapperFailure,
};

/// Answers each question about a cause through a provider for the cause's struct, and for a
/// [`Leaf`] through the one for the struct it holds. It words each class of mistake, and each class
/// of a resolved failure, through a provider for the class's struct in the same way. A context
/// delegates each of these components here.
pub struct SharedWordings;

delegate_components! {
    SharedWordings {
        open {
            CauseDescriberComponent,
            CauseHelperComponent,
            FixClearerComponent,
            CauseReconcilerComponent,
            StepOmitterComponent,
            UnimplementedProviderRecognizerComponent,
            FieldlessVariantNamerComponent,
            DataStateRecognizerComponent,
            ClassPlannerComponent,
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
            VariantsNotExtracted,
            VariantTypeMismatch,
        ]: NoHelp,
        @CauseHelperComponent.Leaf: UseDispatch,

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
            VariantsNotExtracted,
            VariantTypeMismatch,
            FieldlessVariant,
        ]: LeaveUnchanged,
        @CauseReconcilerComponent.Leaf: UseDispatch,

        @StepOmitterComponent.FieldsNotSet: OmitUnsetFieldStep,
        @StepOmitterComponent.[
            Field,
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
            FieldAlreadySet,
            MissingVariant,
            VariantAlreadyExtracted,
            VariantsNotExtracted,
            VariantTypeMismatch,
            DataTraitUnimplemented,
            FieldNotOptional,
            PartialLacksDataTrait,
            PayloadWithoutTrait,
            FieldlessVariant,
            SourceWithoutErrorKind,
        ]: LeaveUnchanged,
        @StepOmitterComponent.Leaf: UseDispatch,

        @UnimplementedProviderRecognizerComponent.NotAProvider: RecognizeNotAProvider,
        @UnimplementedProviderRecognizerComponent.[
            Field,
            FieldTypeMismatch,
            UnderivedFields,
            CopiedFieldNotCopy,
            MissingWiring,
            MissingRedirectWiring,
            MissingDispatchEntry,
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
            DataTraitUnimplemented,
            FieldNotOptional,
            PartialLacksDataTrait,
            PayloadWithoutTrait,
            FieldlessVariant,
            SourceWithoutErrorKind,
        ]: AnswerNo,
        @UnimplementedProviderRecognizerComponent.Leaf: UseDispatch,

        @FieldlessVariantNamerComponent.MissingRedirectWiring: NameNilPayloadVariant,
        @FieldlessVariantNamerComponent.[
            Field,
            FieldTypeMismatch,
            UnderivedFields,
            CopiedFieldNotCopy,
            MissingWiring,
            MissingDispatchEntry,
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
            DataTraitUnimplemented,
            FieldNotOptional,
            PartialLacksDataTrait,
            PayloadWithoutTrait,
            FieldlessVariant,
            SourceWithoutErrorKind,
        ]: LeaveUnchanged,
        @FieldlessVariantNamerComponent.Leaf: UseDispatch,

        @DataStateRecognizerComponent.[
            FieldAlreadySet,
            FieldsNotSet,
            MissingVariant,
            VariantAlreadyExtracted,
            VariantsNotExtracted,
            FieldNotOptional,
            PartialLacksDataTrait,
        ]: IsDataState,
        @DataStateRecognizerComponent.[
            Field,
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
        @ClassPlannerComponent.LoopKeyWithoutVariable: PlanLoopKeyWithoutVariable,
        @ClassPlannerComponent.GenericDefaultImpl: PlanGenericDefaultImpl,
        @ClassPlannerComponent.EntryParametersNotInKey: PlanEntryParametersNotInKey,
        @ClassPlannerComponent.UndeclaredTrait: PlanUndeclaredTrait,
        @ClassPlannerComponent.CompositeStepOutOfOrder: PlanCompositeStepOutOfOrder,
        @ClassPlannerComponent.QuestionMarkOnForeignError: PlanQuestionMarkOnForeignError,
        @ClassPlannerComponent.UntypedRaise: PlanUntypedRaise,
        @ClassPlannerComponent.WrapForeignError: PlanWrapForeignError,
        @ClassPlannerComponent.LogFieldNotLogValue: PlanLogFieldNotLogValue,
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
        @ClassPlannerComponent.DerivedComponentName: PlanDerivedComponentName,
        @ClassPlannerComponent.KeyNamesNoComponent: PlanKeyNamesNoComponent,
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

        @FailureClassWorderComponent.ProviderFailure: WordProviderFailure,
        @FailureClassWorderComponent.DataOperationFailure: WordDataOperationFailure,
        @FailureClassWorderComponent.BuilderStepFailure: WordBuilderStepFailure,
        @FailureClassWorderComponent.ConsumerFailure: WordConsumerFailure,
        @FailureClassWorderComponent.WrapperFailure: WordWrapperFailure,
        @FailureClassWorderComponent.ResolvedClass: UseDispatch,
    }
}
