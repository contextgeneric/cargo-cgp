//! How every shipped context words a cause.

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

use crate::diagnosis::cause::CauseDescriberComponent;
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

/// Words each kind of cause through the provider of its struct, and a [`Leaf`] through the one of
/// the struct it holds. A context delegates its describer here.
pub struct SharedWordings;

delegate_components! {
    SharedWordings {
        open CauseDescriberComponent;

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
    }
}
