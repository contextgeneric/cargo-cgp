//! How every shipped context answers the questions about a cause.

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

use crate::diagnosis::cause::{CauseDescriberComponent, CauseHelperComponent, NoHelp};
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
use crate::diagnosis::leaf::{
    AssocTypeMismatch, Bound, CopiedFieldNotCopy, DataTraitUnimplemented, Field, FieldAlreadySet,
    FieldNotOptional, FieldTypeMismatch, FieldlessVariant, FieldsNotSet, Leaf,
    MissingDispatchEntry, MissingRedirectWiring, MissingVariant, MissingWiring, NotAProvider,
    PartialLacksDataTrait, PayloadWithoutTrait, ProviderForOtherArguments, SourceWithoutErrorKind,
    UnboundedParameter, UnderivedFields, VariantAlreadyExtracted, VariantTypeMismatch,
    VariantsNotExtracted, WiringWithoutProviderFor,
};
use crate::diagnosis::wording::{
    HelpAssocTypeMismatch, HelpBound, HelpCopiedFieldNotCopy, HelpDataTraitUnimplemented,
    HelpField, HelpFieldAlreadySet, HelpFieldNotOptional, HelpFieldlessVariant, HelpFieldsNotSet,
    HelpMissingDispatchEntry, HelpMissingRedirectWiring, HelpMissingVariant, HelpMissingWiring,
    HelpNotAProvider, HelpPartialLacksDataTrait, HelpPayloadWithoutTrait,
    HelpSourceWithoutErrorKind, HelpUnboundedParameter, HelpUnderivedFields,
    HelpWiringWithoutProviderFor,
};

/// Answers each question about a cause through a provider for the cause's struct, and for a
/// [`Leaf`] through the one for the struct it holds. A context delegates each of these components
/// here.
pub struct SharedWordings;

delegate_components! {
    SharedWordings {
        open { CauseDescriberComponent, CauseHelperComponent };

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
    }
}
