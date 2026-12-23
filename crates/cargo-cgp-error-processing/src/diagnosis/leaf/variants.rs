//! The causes a dependency chain bottoms out on.

use crate::diagnosis::leaf::{
    AssocTypeMismatch, Bound, CopiedFieldNotCopy, DataTraitUnimplemented, ErrorKindFix, Field,
    FieldAlreadySet, FieldNotOptional, FieldTypeMismatch, FieldsNotSet, MissingDispatchEntry,
    MissingRedirectWiring, MissingVariant, MissingWiring, NotAProvider, PartialLacksDataTrait,
    PayloadFix, ProviderForOtherArguments, UnboundedParameter, UnderivedFields,
    VariantAlreadyExtracted, VariantTypeMismatch, VariantsNotExtracted, WiringWithoutProviderFor,
};

/// What a resolved dependency chain bottoms out on: the actual root cause the tree leads to.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Leaf {
    /// A field that is missing, or that its struct does not derive.
    Field(Field),
    /// A field of another type than the required one.
    FieldTypeMismatch(FieldTypeMismatch),
    /// Several fields that one struct does not derive.
    UnderivedFields(UnderivedFields),
    /// A component that the context does not wire.
    MissingWiring(MissingWiring),
    /// An entry that a provider's table lacks.
    MissingDispatchEntry(MissingDispatchEntry),
    /// A type wired where a provider was expected.
    NotAProvider(NotAProvider),
    /// A provider that implements its trait for other arguments.
    ProviderForOtherArguments(ProviderForOtherArguments),
    /// A hand-written entry without an `IsProviderFor` impl.
    WiringWithoutProviderFor(WiringWithoutProviderFor),
    /// A type parameter without the bound that a call needs.
    UnboundedParameter(UnboundedParameter),
    /// A redirect path that no entry terminates.
    MissingRedirectWiring(MissingRedirectWiring),
    /// An associated type that is another type than the required one.
    AssocTypeMismatch(AssocTypeMismatch),
    /// A builder's field that is set twice.
    FieldAlreadySet(FieldAlreadySet),
    /// Fields that a builder does not hold yet.
    FieldsNotSet(FieldsNotSet),
    /// A variant that the enum does not declare.
    MissingVariant(MissingVariant),
    /// A variant that is extracted twice.
    VariantAlreadyExtracted(VariantAlreadyExtracted),
    /// Variants that an extractor still holds.
    VariantsNotExtracted(VariantsNotExtracted),
    /// A variant whose payload is another type than the required one.
    VariantTypeMismatch(VariantTypeMismatch),
    /// A type without a trait that a data derive supplies.
    DataTraitUnimplemented(DataTraitUnimplemented),
    /// A builder's field that is not held as optional.
    FieldNotOptional(FieldNotOptional),
    /// A partial value given where its struct or enum belongs.
    PartialLacksDataTrait(PartialLacksDataTrait),
    /// A field read by value whose type is not `Copy`.
    CopiedFieldNotCopy(CopiedFieldNotCopy),
    /// A source error that an error raiser dispatches on its `ErrorImplKind`, which the type lacks:
    /// it implements no `core::error::Error`, and its crate declares no kind for it.
    SourceWithoutErrorKind {
        /// The source error's type, e.g. `ConfigError`.
        source: String,
        /// The context that raises it, e.g. `App`, which keeps each context's cause apart.
        context: String,
        /// The impl and the route a `help` names. Like [`NearMiss`](super::NearMiss), it is not
        /// part of the leaf's identity.
        fix: ErrorKindFix,
    },
    /// A payload of an enum's variant that lacks the trait a `#[cgp_auto_dispatch]` trait's walk
    /// dispatches to it. The macro implements the trait for the enum by calling each variant's
    /// payload, so its blanket impl requires every payload to implement the trait.
    PayloadWithoutTrait {
        /// The payload's type, e.g. `Square`.
        payload: String,
        /// The variant that holds it, e.g. `Square`.
        variant: String,
        /// The dispatched trait, e.g. `HasArea`.
        trait_name: String,
        /// The enum, when the walk's context is the enum that declares the variant, e.g. `Shape`.
        owner: Option<String>,
        /// Whether the crate may implement the trait for the payload. Like
        /// [`NearMiss`](super::NearMiss), it is not part of the leaf's identity.
        fix: PayloadFix,
    },
    /// A fieldless variant of an enum under a `#[cgp_auto_dispatch]` trait's walk. The walk reads
    /// its payload as `Nil`, which lacks the trait. An impl for `Nil` would conflict with the
    /// macro's blanket impl.
    FieldlessVariant {
        /// The variant, e.g. `Empty`.
        variant: String,
        /// The dispatched trait, e.g. `HasArea`.
        trait_name: String,
        /// The enum, when the walk's context is the enum that declares the variant, e.g. `Shape`.
        owner: Option<String>,
    },
    /// Any other terminal unmet bound.
    Bound(Bound),
}

impl Leaf {
    /// Leave out the builder step whose method is `step` from an unset field's step list. A step
    /// whose own call fails cannot set the field before it runs. Any other leaf is unchanged.
    pub fn without_step(&mut self, step: &str) {
        if let Leaf::FieldsNotSet(FieldsNotSet { steps, .. }) = self {
            steps.without_step(step);
        }
    }

    /// Name `variant` as the fieldless variant whose `Nil` payload this leaf's path looks up, when
    /// the path ends in `Nil`. Any other leaf is unchanged.
    ///
    /// Precondition: the leaf is below the dispatch step to `variant`.
    pub fn below_fieldless_variant(&mut self, variant: &str) {
        if let Leaf::MissingRedirectWiring(MissingRedirectWiring { nil_payload, .. }) = self
            && nil_payload.nil_key
        {
            nil_payload.variant = Some(variant.to_owned());
        }
    }

    /// Whether this cause is the state of a field or variant that an extensible-data operation does
    /// not allow (set twice, not set, extracted twice, not extracted, not optional), a variant the
    /// operation names that the enum lacks, or a partial value given where its struct or enum
    /// belongs: a cause read off a partial value's presence markers or a variant list.
    pub fn is_data_state(&self) -> bool {
        matches!(
            self,
            Leaf::FieldAlreadySet(_)
                | Leaf::FieldsNotSet(_)
                | Leaf::FieldNotOptional(_)
                | Leaf::MissingVariant(_)
                | Leaf::VariantAlreadyExtracted(_)
                | Leaf::VariantsNotExtracted(_)
                | Leaf::PartialLacksDataTrait(_)
        )
    }
}

// A leaf carries no separate identity key: two causes are the same cause exactly when their leaves
// are equal in every field but the facts carried for a `help`, the equality the derived
// `PartialEq` above gives. A key naming only the *thing to fix* (a field or associated-type name)
// would merge two leaves naming the same thing on different owners into one cause whose heading
// could name only the first of them. Whole-leaf equality keeps the useful merge (one leaf reached
// by several paths, which is how a diamond survives to the renderer) and separates the rest.
