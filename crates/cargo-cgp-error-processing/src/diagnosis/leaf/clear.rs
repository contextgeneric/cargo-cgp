//! Resetting the facts a leaf carries for its `help`s alone.

use crate::diagnosis::leaf::{
    AssocTypeMismatch, Bound, CopiedFieldNotCopy, DataTraitUnimplemented, Field, FieldAlreadySet,
    FieldNotOptional, FieldsNotSet, Leaf, MissingRedirectWiring, MissingVariant, MissingWiring,
    NotAProvider, PartialLacksDataTrait, PayloadWithoutTrait, SourceWithoutErrorKind,
    WiringWithoutProviderFor,
};

impl Leaf {
    /// The leaf's identity: the leaf without the facts it carries for its `help`s. Two causes are
    /// the same cause exactly when their identities are equal.
    pub fn identity(&self) -> Leaf {
        let mut identity = self.clone();
        identity.clear_fix();
        identity
    }

    /// Reset the facts the leaf carries for its `help`s alone. The match names every variant, so a
    /// new one has to say which of its facts are not part of its identity.
    pub fn clear_fix(&mut self) {
        match self {
            Leaf::Field(Field { fix, .. }) => *fix = Default::default(),
            Leaf::MissingWiring(MissingWiring { fix, .. }) => *fix = Default::default(),
            Leaf::NotAProvider(NotAProvider { fix, .. }) => *fix = Default::default(),
            Leaf::WiringWithoutProviderFor(WiringWithoutProviderFor { delegate, .. }) => {
                *delegate = Default::default();
            }
            Leaf::MissingRedirectWiring(MissingRedirectWiring { fix, .. }) => {
                *fix = Default::default();
            }
            Leaf::AssocTypeMismatch(AssocTypeMismatch { dispatch, .. }) => {
                *dispatch = Default::default();
            }
            Leaf::FieldAlreadySet(FieldAlreadySet { steps, .. })
            | Leaf::FieldsNotSet(FieldsNotSet { steps, .. }) => *steps = Default::default(),
            Leaf::MissingVariant(MissingVariant { similar, .. }) => *similar = Default::default(),
            Leaf::DataTraitUnimplemented(DataTraitUnimplemented { derive, .. }) => {
                *derive = Default::default();
            }
            Leaf::FieldNotOptional(FieldNotOptional { convert, .. }) => {
                *convert = Default::default();
            }
            Leaf::PartialLacksDataTrait(PartialLacksDataTrait { replacement, .. }) => {
                *replacement = Default::default();
            }
            Leaf::CopiedFieldNotCopy(CopiedFieldNotCopy { fix, .. }) => *fix = Default::default(),
            Leaf::SourceWithoutErrorKind(SourceWithoutErrorKind { fix, .. }) => {
                *fix = Default::default();
            }
            Leaf::PayloadWithoutTrait(PayloadWithoutTrait { fix, .. }) => *fix = Default::default(),
            Leaf::Bound(Bound { fix, .. }) => *fix = Default::default(),
            Leaf::FieldTypeMismatch(_)
            | Leaf::UnderivedFields(_)
            | Leaf::MissingDispatchEntry(_)
            | Leaf::ProviderForOtherArguments(_)
            | Leaf::UnboundedParameter(_)
            | Leaf::VariantAlreadyExtracted(_)
            | Leaf::VariantsNotExtracted(_)
            | Leaf::VariantTypeMismatch(_)
            | Leaf::FieldlessVariant(_) => {}
        }
    }
}
