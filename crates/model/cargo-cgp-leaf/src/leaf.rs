//! The causes a dependency chain bottoms out on.
//!
//! These are the rustc-free leaf types that the typed resolver produces and that other crates turn
//! into diagnostic text. They carry only owned `String`s, no compiler handles, so they outlive the
//! inference contexts that the resolver reads them from. Each variant of [`Leaf`] holds a
//! struct of the same name, from the crate of its domain under `crates/domain/`. Each domain has an
//! enum of its own causes, which widens into [`Leaf`].

use cargo_cgp_bounds::{AbstractTypeBound, AssocTypeMismatch, Bound, UnboundedParameter};
use cargo_cgp_data::{
    DataTraitUnimplemented, FieldAlreadySet, FieldNotOptional, FieldsAreOptional, FieldsNotSet,
    MissingVariant, PartialLacksDataTrait, VariantAlreadyExtracted, VariantTypeMismatch,
    VariantsNotExtracted,
};
use cargo_cgp_dispatch::{FieldlessVariant, PayloadWithoutTrait};
use cargo_cgp_errors::SourceWithoutErrorKind;
use cargo_cgp_fields::{CopiedFieldNotCopy, Field, FieldTypeMismatch, UnderivedFields};
use cargo_cgp_providers::{NotAProvider, ProviderForOtherArguments, WiringWithoutProviderFor};
use cargo_cgp_wiring::{MissingDispatchEntry, MissingRedirectWiring, MissingWiring};
use cgp::prelude::*;

/// What a resolved dependency chain bottoms out on: the actual root cause the tree leads to.
#[derive(Debug, Clone, PartialEq, Eq, Hash, CgpData)]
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
    /// An abstract type that is bound to a type without a bound that it asks for.
    AbstractTypeBound(AbstractTypeBound),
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
    /// A builder's fields that are held as optional.
    FieldsAreOptional(FieldsAreOptional),
    /// A partial value given where its struct or enum belongs.
    PartialLacksDataTrait(PartialLacksDataTrait),
    /// A field read by value whose type is not `Copy`.
    CopiedFieldNotCopy(CopiedFieldNotCopy),
    /// A source error without an error kind.
    SourceWithoutErrorKind(SourceWithoutErrorKind),
    /// A variant's payload without the dispatched trait.
    PayloadWithoutTrait(PayloadWithoutTrait),
    /// A fieldless variant under a dispatch walk.
    FieldlessVariant(FieldlessVariant),
    /// Any other terminal unmet bound.
    Bound(Bound),
}
