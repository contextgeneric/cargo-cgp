//! The causes a dependency chain bottoms out on.

use crate::diagnosis::leaf::{
    AssocTypeMismatch, Bound, CopiedFieldNotCopy, DeriveFix, ErrorKindFix, Field,
    FieldTypeMismatch, MethodFix, MissingDispatchEntry, MissingRedirectWiring, MissingWiring,
    NearMiss, NotAProvider, PayloadFix, ProviderForOtherArguments, StepsFix, UnboundedParameter,
    UnderivedFields, WiringWithoutProviderFor,
};
use crate::diagnosis::node::PartialKind;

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
    /// A field of a record builder that an operation needs unset, which the builder already holds:
    /// a second `build_field`, or a second source of one field in a merge. The builder's partial
    /// type tracks each field's state in a marker, so the operation's `UpdateField` bound finds the
    /// field present where it requires it absent.
    FieldAlreadySet {
        /// The field set twice, e.g. `first_name`.
        name: String,
        /// The struct the builder builds, e.g. `Person`.
        owner: String,
        /// The builder steps that set the field, for the `help`. Like [`NearMiss`], it is not part
        /// of the leaf's identity.
        steps: StepsFix,
    },
    /// Fields of a record builder that an operation needs set, which the builder lacks: a
    /// `finalize_build` before every field is built, or a `take_field` of a field never built.
    FieldsNotSet {
        /// The unset fields, in declaration order, e.g. `["port"]`.
        names: Vec<String>,
        /// The struct the builder builds, e.g. `Config`.
        owner: String,
        /// The builder steps that set each field, for the `help`s. Like [`NearMiss`], it is not
        /// part of the leaf's identity.
        steps: StepsFix,
    },
    /// A variant an extensible-data operation names that the enum does not declare: a cast whose
    /// other enum lacks one of the variants it moves, or a construction by a tag the enum lacks.
    MissingVariant {
        /// The variant the operation names, e.g. `Bar`.
        name: String,
        /// The enum that lacks it, e.g. `Big`.
        owner: String,
        /// A variant the enum declares whose name is a likely slip of this one, for a `help`.
        similar: NearMiss,
    },
    /// A variant an extractor has already ruled out, extracted again: the remainder of an
    /// extraction that did not yield the variant, asked for it a second time.
    VariantAlreadyExtracted {
        /// The variant extracted again, e.g. `Circle`.
        name: String,
        /// The enum the extractor matches, e.g. `Shape`.
        owner: String,
    },
    /// Variants an extractor still holds when it is finalized. A match extracts variants one at a
    /// time, and the remainder finalizes only once every variant is ruled out, so these variants
    /// are the ones the match never handles.
    VariantsNotExtracted {
        /// The variants not yet extracted, in declaration order, e.g. `["Rectangle"]`.
        names: Vec<String>,
        /// The enum the extractor matches, e.g. `Shape`.
        owner: String,
    },
    /// A variant whose payload is not the type an extensible-data operation requires: a cast
    /// between two enums whose variants of one name carry different payloads. The variant
    /// counterpart of [`Leaf::FieldTypeMismatch`].
    VariantTypeMismatch {
        /// The variant, e.g. `Foo`.
        name: String,
        /// The enum whose variant carries the payload, e.g. `FooBarBaz`.
        owner: String,
        /// The payload type the operation requires, e.g. `u64`.
        expected: String,
        /// The payload type the variant declares, e.g. `u32`.
        actual: String,
    },
    /// A type that does not implement a trait an extensible-data operation needs and a data derive
    /// supplies: `HasFields` (from `#[derive(HasFields)]`), `HasExtractor` (from
    /// `#[derive(ExtractField)]`), `HasBuilder` (from `#[derive(BuildField)]`), and the rest.
    DataTraitUnimplemented {
        /// The type, e.g. `Shape`.
        owner: String,
        /// The trait it does not implement, e.g. `HasFields`.
        trait_name: String,
        /// The derive that implements the trait, named for the `help` when `owner` is a struct or
        /// enum the crate defines (so a derive can be added to it), e.g. `HasFields`. `None` when
        /// the derive cannot be added there. Like [`NearMiss`], it is not part of the leaf's
        /// identity.
        derive: DeriveFix,
    },
    /// A field an operation on an optional builder needs held as optional (`set`, `set_optional`),
    /// which the builder holds plainly: the builder is a record's core builder, whose fields are
    /// set or unset, not an optional one.
    FieldNotOptional {
        /// The field, e.g. `foo`.
        name: String,
        /// The struct the builder builds, e.g. `Context`.
        owner: String,
        /// The conversion to an optional builder (`to_optional`), when the builder takes it, for
        /// the `help`. Like [`NearMiss`], it is not part of the leaf's identity.
        convert: MethodFix,
    },
    /// A partial value (a record builder or an enum extractor) given to an operation that needs a
    /// trait the struct or enum itself implements, which no partial value does: `downcast` called
    /// on the remainder of an earlier downcast, where an extractor takes `downcast_fields`.
    PartialLacksDataTrait {
        /// What the partial value is.
        kind: PartialKind,
        /// The struct or enum it builds or matches, e.g. `FooBarBaz`.
        target: String,
        /// The trait it does not implement, e.g. `HasExtractor`.
        trait_name: String,
        /// The method a partial value takes in place of the one called, for the `help`. Like
        /// [`NearMiss`], it is not part of the leaf's identity.
        replacement: MethodFix,
    },
    /// A field read by value whose type is not `Copy`.
    CopiedFieldNotCopy(CopiedFieldNotCopy),
    /// A source error that an error raiser dispatches on its `ErrorImplKind`, which the type lacks:
    /// it implements no `core::error::Error`, and its crate declares no kind for it.
    SourceWithoutErrorKind {
        /// The source error's type, e.g. `ConfigError`.
        source: String,
        /// The context that raises it, e.g. `App`, which keeps each context's cause apart.
        context: String,
        /// The impl and the route a `help` names. Like [`NearMiss`], it is not part of the leaf's
        /// identity.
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
        /// Whether the crate may implement the trait for the payload. Like [`NearMiss`], it is not
        /// part of the leaf's identity.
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
        if let Leaf::FieldsNotSet { steps, .. } = self {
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
            Leaf::FieldAlreadySet { .. }
                | Leaf::FieldsNotSet { .. }
                | Leaf::FieldNotOptional { .. }
                | Leaf::MissingVariant { .. }
                | Leaf::VariantAlreadyExtracted { .. }
                | Leaf::VariantsNotExtracted { .. }
                | Leaf::PartialLacksDataTrait { .. }
        )
    }
}

// A leaf carries no separate identity key: two causes are the same cause exactly when their leaves
// are equal in every field but the facts carried for a `help`, the equality the derived
// `PartialEq` above gives. A key naming only the *thing to fix* (a field or associated-type name)
// would merge two leaves naming the same thing on different owners into one cause whose heading
// could name only the first of them. Whole-leaf equality keeps the useful merge (one leaf reached
// by several paths, which is how a diamond survives to the renderer) and separates the rest.
