//! Causes in extensible data: a builder's or an extractor's state, an enum's variants, or a missing
//! data trait.

use cargo_cgp_partial::PartialKind;
use cgp::prelude::*;

use crate::{StepsFix, SuggestedCall};

/// A cause in extensible data. Each variant has the name of its struct, as in the enum that holds
/// every domain's causes, so this one widens into that one.
#[derive(Debug, Clone, PartialEq, Eq, Hash, CgpData)]
pub enum DataLeaf {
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
}

/// A field of a record builder that an operation needs unset, which the builder already holds:
/// a second `build_field`, or a second source of one field in a merge. The builder's partial
/// type tracks each field's state in a marker, so the operation's `UpdateField` bound finds the
/// field present where it requires it absent.
#[derive(Debug, Clone, PartialEq, Eq, Hash, HasField)]
pub struct FieldAlreadySet {
    /// The field set twice, e.g. `first_name`.
    pub name: String,
    /// The struct the builder builds, e.g. `Person`.
    pub owner: String,
    /// The builder steps that set the field, for the `help`. They are not part of the leaf's
    /// identity.
    pub steps: StepsFix,
}

/// Fields of a record builder that an operation needs set, which the builder lacks: a
/// `finalize_build` before every field is built, or a `take_field` of a field never built.
#[derive(Debug, Clone, PartialEq, Eq, Hash, HasField)]
pub struct FieldsNotSet {
    /// The unset fields, in declaration order, e.g. `["port"]`.
    pub names: Vec<String>,
    /// The struct the builder builds, e.g. `Config`.
    pub owner: String,
    /// The builder steps that set each field, for the `help`s. They are not part of the leaf's
    /// identity.
    pub steps: StepsFix,
}

/// A variant an extensible-data operation names that the enum does not declare: a cast whose
/// other enum lacks one of the variants it moves, or a construction by a tag the enum lacks.
#[derive(Debug, Clone, PartialEq, Eq, Hash, HasField)]
pub struct MissingVariant {
    /// The variant the operation names, e.g. `Bar`.
    pub name: String,
    /// The enum that lacks it, e.g. `Big`.
    pub owner: String,
    /// A variant the enum declares whose name is a likely slip of this one (`similar_name` in
    /// `cargo-cgp-similar`), for a `help`. It is not part of the leaf's identity.
    pub similar: Option<String>,
}

/// A variant an extractor has already ruled out, extracted again: the remainder of an
/// extraction that did not yield the variant, asked for it a second time.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct VariantAlreadyExtracted {
    /// The variant extracted again, e.g. `Circle`.
    pub name: String,
    /// The enum the extractor matches, e.g. `Shape`.
    pub owner: String,
}

/// Variants an extractor still holds when it is finalized. A match extracts variants one at a
/// time, and the remainder finalizes only once every variant is ruled out, so these variants
/// are the ones the match never handles.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct VariantsNotExtracted {
    /// The variants not yet extracted, in declaration order, e.g. `["Rectangle"]`.
    pub names: Vec<String>,
    /// The enum the extractor matches, e.g. `Shape`.
    pub owner: String,
}

/// A variant whose payload is not the type an extensible-data operation requires: a cast
/// between two enums whose variants of one name carry different payloads. The variant
/// counterpart of a field of the wrong type.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct VariantTypeMismatch {
    /// The variant, e.g. `Foo`.
    pub name: String,
    /// The enum whose variant carries the payload, e.g. `FooBarBaz`.
    pub owner: String,
    /// The payload type the operation requires, e.g. `u64`.
    pub expected: String,
    /// The payload type the variant declares, e.g. `u32`.
    pub actual: String,
}

/// A type that does not implement a trait an extensible-data operation needs and a data derive
/// supplies: `HasFields` (from `#[derive(HasFields)]`), `HasExtractor` (from
/// `#[derive(ExtractField)]`), `HasBuilder` (from `#[derive(BuildField)]`), and the rest.
#[derive(Debug, Clone, PartialEq, Eq, Hash, HasField)]
pub struct DataTraitUnimplemented {
    /// The type, e.g. `Shape`.
    pub owner: String,
    /// The trait it does not implement, e.g. `HasFields`.
    pub trait_name: String,
    /// The derive that implements the trait, named for the `help` when `owner` is a struct or enum
    /// the crate defines (so a derive can be added to it), e.g. `HasFields`. `None` when the derive
    /// cannot be added there. It is not part of the leaf's identity.
    pub derive: Option<String>,
}

/// A field an operation on an optional builder needs held as optional (`set`, `set_optional`),
/// which the builder holds plainly: the builder is a record's core builder, whose fields are
/// set or unset, not an optional one.
#[derive(Debug, Clone, PartialEq, Eq, Hash, HasField)]
pub struct FieldNotOptional {
    /// The field, e.g. `foo`.
    pub name: String,
    /// The struct the builder builds, e.g. `Context`.
    pub owner: String,
    /// The conversion to an optional builder (`to_optional`), when the builder takes it, for the
    /// `help`. It is not part of the leaf's identity.
    pub convert: Option<SuggestedCall>,
}

/// Fields that an optional builder holds as optional, which an operation needs plainly unset or
/// set: a builder step or `build_field` after `to_optional`, or a `take_field`, a read, or a
/// `finalize_build` of such a field. The counterpart of [`FieldNotOptional`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FieldsAreOptional {
    /// The fields, in declaration order, e.g. `["port"]`. Only a finalize needs several.
    pub names: Vec<String>,
    /// The struct the builder builds, e.g. `App`.
    pub owner: String,
    /// The state that the operation needs each field to be in.
    pub needed: NeededState,
}

/// A state of a builder's field that an operation can need, beside the optional one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NeededState {
    /// The builder must not hold the field yet.
    Unset,
    /// The builder must hold the field.
    Set,
}

/// A partial value (a record builder or an enum extractor) given to an operation that needs a
/// trait the struct or enum itself implements, which no partial value does: `downcast` called
/// on the remainder of an earlier downcast, where an extractor takes `downcast_fields`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, HasField)]
pub struct PartialLacksDataTrait {
    /// What the partial value is.
    pub kind: PartialKind,
    /// The struct or enum it builds or matches, e.g. `FooBarBaz`.
    pub target: String,
    /// The trait it does not implement, e.g. `HasExtractor`.
    pub trait_name: String,
    /// The method a partial value takes in place of the one called, for the `help`. It is not part
    /// of the leaf's identity.
    pub replacement: Option<SuggestedCall>,
}
