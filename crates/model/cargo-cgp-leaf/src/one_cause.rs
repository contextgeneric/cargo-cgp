//! The questions that concern one kind of cause, answered for the whole [`Leaf`].
//!
//! Each provider asks the context about the struct of that one kind. It answers for the others
//! itself, so a kind that [`Leaf`] gains needs no entry for these questions.

use cargo_cgp_cause::{
    CanNameFieldlessVariant, CanOmitStep, CanRecognizeUnimplementedProvider, FieldlessVariantNamer,
    FieldlessVariantNamerComponent, StepOmitter, StepOmitterComponent,
    UnimplementedProviderRecognizer, UnimplementedProviderRecognizerComponent,
};
use cargo_cgp_data::FieldsNotSet;
use cargo_cgp_providers::NotAProvider;
use cargo_cgp_wiring::MissingRedirectWiring;
use cgp::prelude::*;

use crate::Leaf;

/// Leaves a step out of the fields that a builder does not hold yet, and any other leaf as it is.
#[cgp_impl(new OmitStepOfLeaf)]
#[uses(CanOmitStep<FieldsNotSet>)]
impl StepOmitter<Leaf> {
    fn omit_step(&self, leaf: &mut Leaf, step: &str) {
        if let Leaf::FieldsNotSet(cause) = leaf {
            self.omit_step(cause, step);
        }
    }
}

/// Names the fieldless variant on a missing path, and leaves any other leaf as it is.
#[cgp_impl(new NameFieldlessVariantOfLeaf)]
#[uses(CanNameFieldlessVariant<MissingRedirectWiring>)]
impl FieldlessVariantNamer<Leaf> {
    fn name_fieldless_variant(&self, leaf: &mut Leaf, variant: &str) {
        if let Leaf::MissingRedirectWiring(cause) = leaf {
            self.name_fieldless_variant(cause, variant);
        }
    }
}

/// Recognizes a provider without an impl in the leaf on a type that is no provider, and in no
/// other leaf.
#[cgp_impl(new RecognizeUnimplementedProviderOfLeaf)]
#[uses(CanRecognizeUnimplementedProvider<NotAProvider>)]
impl UnimplementedProviderRecognizer<Leaf> {
    fn is_unimplemented_provider(&self, leaf: &Leaf, provider: &str) -> bool {
        match leaf {
            Leaf::NotAProvider(cause) => self.is_unimplemented_provider(cause, provider),
            _ => false,
        }
    }
}
