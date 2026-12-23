//! How every shipped context answers the questions about a cause.

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

use crate::diagnosis::answer::{OmitUnsetFieldStep, RecognizeNotAProvider};
use crate::diagnosis::cause::{
    AnswerNo, CauseDescriberComponent, CauseHelperComponent, CauseReconcilerComponent,
    FixClearerComponent, KeepAgreedField, LeaveUnchanged, NoHelp, ResetField, StepOmitterComponent,
    UnimplementedProviderRecognizerComponent,
};
use crate::diagnosis::describe::{
    DescribeAssocTypeMismatch, DescribeBound, DescribeCopiedFieldNotCopy,
    DescribeDataTraitUnimplemented, DescribeField, DescribeFieldAlreadySet,
    DescribeFieldNotOptional, DescribeFieldTypeMismatch, DescribeFieldlessVariant,
    DescribeFieldsNotSet, DescribeMissingDispatchEntry, DescribeMissingRedirectWiring,
    DescribeMissingVariant, DescribeMissingWiring, DescribeNotAProvider,
    DescribePartialLacksDataTrait, DescribePayloadWithoutTrait, DescribeProviderForOtherArguments,
    DescribeSourceWithoutErrorKind, DescribeUnboundedParameter, DescribeUnderivedFields,
    DescribeVariantAlreadyExtracted, DescribeVariantTypeMismatch, DescribeVariantsNotExtracted,
    DescribeWiringWithoutProviderFor,
};
use crate::diagnosis::help::{
    HelpAssocTypeMismatch, HelpBound, HelpCopiedFieldNotCopy, HelpDataTraitUnimplemented,
    HelpField, HelpFieldAlreadySet, HelpFieldNotOptional, HelpFieldlessVariant, HelpFieldsNotSet,
    HelpMissingDispatchEntry, HelpMissingRedirectWiring, HelpMissingVariant, HelpMissingWiring,
    HelpNotAProvider, HelpPartialLacksDataTrait, HelpPayloadWithoutTrait,
    HelpSourceWithoutErrorKind, HelpUnboundedParameter, HelpUnderivedFields,
    HelpWiringWithoutProviderFor,
};
use crate::diagnosis::leaf::{
    AssocTypeMismatch, Bound, CopiedFieldNotCopy, DataTraitUnimplemented, Field, FieldAlreadySet,
    FieldNotOptional, FieldTypeMismatch, FieldlessVariant, FieldsNotSet, Leaf,
    MissingDispatchEntry, MissingRedirectWiring, MissingVariant, MissingWiring, NotAProvider,
    PartialLacksDataTrait, PayloadWithoutTrait, ProviderForOtherArguments, SourceWithoutErrorKind,
    UnboundedParameter, UnderivedFields, VariantAlreadyExtracted, VariantTypeMismatch,
    VariantsNotExtracted, WiringWithoutProviderFor,
};
use crate::diagnosis::reconcile::{
    ReconcileCopiedFieldNotCopy, ReconcileField, ReconcileMissingRedirectWiring,
    ReconcileMissingWiring, ReconcileNotAProvider, ReconcilePayloadWithoutTrait,
    ReconcileSourceWithoutErrorKind,
};

/// Answers each question about a cause through a provider for the cause's struct, and for a
/// [`Leaf`] through the one for the struct it holds. A context delegates each of these components
/// here.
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
    }
}
