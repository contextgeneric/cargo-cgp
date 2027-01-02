//! The `cgp-field` crate and the field-access and extensible-data items it defines.

/// The getter provider that reads one named field, defined by [`CGP_FIELD_CRATE`].
pub const USE_FIELD_TYPE: &str = "UseField";

/// The owned-read trait (defined by [`CGP_FIELD_CRATE`]) that a bare owned `#[implicit]` argument
/// reads its field through, by value.
pub const VALUE_GETTER_TRAIT: &str = "ValueGetter";

/// The getter (defined by [`CGP_FIELD_CRATE`]) that reads a field by value with a copy, whose
/// [`VALUE_GETTER_TRAIT`] impl requires the field's type to be `Copy`.
pub const COPY_FIELD_TYPE: &str = "CopyField";

/// The getter (defined by [`CGP_FIELD_CRATE`]) that reads a field by value with a clone, whose
/// [`VALUE_GETTER_TRAIT`] impl requires the field's type to be `Clone`.
pub const CLONE_FIELD_TYPE: &str = "CloneField";

/// The function (defined by [`CGP_FIELD_CRATE`]) that the getter macros call to copy an owned
/// return. Its `T: Copy` bound fails for a return type that is not `Copy`.
pub const COPY_VALUE_FN: &str = "copy_value";

/// The item name of the field-access trait whose unmet bound is the root cause the typed
/// resolver reports, paired with [`CGP_FIELD_CRATE`] to confirm a leaf obligation is a
/// genuine CGP `HasField` before decoding its `Symbol!` field name.
pub const HAS_FIELD_TRAIT: &str = "HasField";

/// The item name of the trait that lets a field be changed, defined by [`CGP_FIELD_CRATE`] beside
/// [`HAS_FIELD_TRAIT`], which is its supertrait.
pub const HAS_FIELD_MUT_TRAIT: &str = "HasFieldMut";

/// The crate that defines [`HAS_FIELD_TRAIT`], distinct from
/// [`CGP_COMPONENT_CRATE`](super::CGP_COMPONENT_CRATE), since `HasField` lives in `cgp-field`, not
/// `cgp-component`.
pub const CGP_FIELD_CRATE: &str = "cgp_field";

/// The name of the type-level sum-list cell (defined by [`CGP_FIELD_CRATE`]): a `Sum!` expands to a
/// right-nested `Either<Head, Tail>` spine ended by [`VOID_TYPE`]. The dependency-tree renderer
/// resugars such a spine back to `Sum![…]`, anchored by `DefId` to `cgp-field`.
pub const EITHER_TYPE: &str = "Either";

/// The name of the type-level empty-sum terminator (defined by [`CGP_FIELD_CRATE`]) that closes an
/// `Either` spine: the sum counterpart of [`NIL_TYPE`](super::NIL_TYPE).
pub const VOID_TYPE: &str = "Void";

/// The name of the type-level lifetime lift (defined by [`CGP_FIELD_CRATE`]): `Life<'a>` stands in
/// for the lifetime `'a` wherever a component's parameters must all be types: the `Params` slot of
/// `CanUseComponent`/`IsProviderFor` and a `check_components!` entry. The resolver reads the region
/// back out of it when it rebuilds a real consumer obligation, whose trait wants the lifetime in a
/// region slot, not a type standing in for one.
pub const LIFE_TYPE: &str = "Life";

/// The name of the type-level field cell (defined by [`CGP_FIELD_CRATE`]): `Field<Tag, Value>`
/// pairs a `Symbol!` name tag or an [`INDEX_TYPE`] position tag with a value type. When every
/// element of a resugared `Product!`/`Sum!` list is a `Field`, the dependency-tree renderer
/// resugars the whole list to the CGP `Struct!`/`Enum!` shape it describes, where the shape has an
/// exact spelling. Anchored by `DefId` to `cgp-field`.
pub const FIELD_TYPE: &str = "Field";

/// The name of the type-level position tag (defined by [`CGP_FIELD_CRATE`]): `Index<N>` tags the
/// `N`th field of a tuple struct or tuple variant inside a [`FIELD_TYPE`] cell, and lets a field
/// list resugar to the tuple form `Struct!(A, B)`.
pub const INDEX_TYPE: &str = "Index";

/// The trait (defined by [`CGP_FIELD_CRATE`]) every partial record or enum a data derive generates
/// implements, naming the struct or enum it builds or matches as its `Target`. Its impl marks
/// `__PartialPerson<…>` as a partial value rather than an ordinary type.
pub const PARTIAL_DATA_TRAIT: &str = "PartialData";

/// The associated type of [`PARTIAL_DATA_TRAIT`] that names a partial value's struct or enum.
pub const PARTIAL_DATA_TARGET: &str = "Target";

/// The start of the name that a data derive gives a partial value's type, as `__PartialApp` for a
/// builder of `App` and `__PartialRefShape` for an extractor that borrows a `Shape`.
pub const PARTIAL_TYPE_PREFIX: &str = "__Partial";

/// The presence-marker trait (defined by [`CGP_FIELD_CRATE`]): a partial value's field or variant
/// is stored as `<M as MapType>::Map<T>`, so its marker parameter `M` records the field's state.
pub const MAP_TYPE_TRAIT: &str = "MapType";

/// The presence markers (defined by [`CGP_FIELD_CRATE`]): a field held (`IsPresent`), not yet set
/// (`IsNothing`), ruled out of an extractor (`IsVoid`), or optional (`IsOptional`).
pub const IS_PRESENT_TYPE: &str = "IsPresent";

/// See [`IS_PRESENT_TYPE`].
pub const IS_NOTHING_TYPE: &str = "IsNothing";

/// See [`IS_PRESENT_TYPE`].
pub const IS_VOID_TYPE: &str = "IsVoid";

/// See [`IS_PRESENT_TYPE`].
pub const IS_OPTIONAL_TYPE: &str = "IsOptional";

/// The borrow markers (defined by [`CGP_FIELD_CRATE`]) a reference extractor's partial enum carries
/// first, saying whether it holds shared (`IsRef`) or mutable (`IsMut`) references to its payloads.
pub const IS_REF_TYPE: &str = "IsRef";

/// See [`IS_REF_TYPE`].
pub const IS_MUT_TYPE: &str = "IsMut";

/// The extensible-data traits (defined by [`CGP_FIELD_CRATE`]) whose unmet obligation the data
/// leaf reads: a builder's per-field update and finalize, an extractor's per-variant extraction and
/// finalize, and an enum's construction by variant.
pub const UPDATE_FIELD_TRAIT: &str = "UpdateField";

/// See [`UPDATE_FIELD_TRAIT`].
pub const FINALIZE_BUILD_TRAIT: &str = "FinalizeBuild";

/// See [`UPDATE_FIELD_TRAIT`].
pub const EXTRACT_FIELD_TRAIT: &str = "ExtractField";

/// See [`UPDATE_FIELD_TRAIT`].
pub const FINALIZE_EXTRACT_TRAIT: &str = "FinalizeExtract";

/// See [`UPDATE_FIELD_TRAIT`].
pub const FROM_VARIANT_TRAIT: &str = "FromVariant";

/// The associated type of [`UPDATE_FIELD_TRAIT`] that names a field's state before the update, and
/// of [`FROM_VARIANT_TRAIT`] that names a variant's payload.
pub const MAPPER_ASSOC: &str = "Mapper";

/// See [`MAPPER_ASSOC`].
pub const VALUE_ASSOC: &str = "Value";

/// The field-access traits (defined by [`CGP_FIELD_CRATE`]) beside its extensible-data
/// operations: reading or writing one field of a value by its tag, which is not an operation on a
/// whole record or enum.
pub const FIELD_ACCESS_TRAITS: &[&str] = &[
    HAS_FIELD_TRAIT,
    HAS_FIELD_MUT_TRAIT,
    "FieldGetter",
    "MutFieldGetter",
];

/// Each extensible-data operation on a struct or enum value paired with its counterpart on a
/// partial value, both defined by [`CGP_FIELD_CRATE`]: a downcast of an enum, and a downcast of an
/// extractor (the remainder of an earlier downcast).
pub const PARTIAL_VALUE_OPERATIONS: &[(&str, &str)] = &[("CanDowncast", "CanDowncastFields")];

/// Each extensible-data trait a type implements only through a derive, paired with that derive:
/// the traits the data leaf reports as unimplemented on a struct or enum, naming the derive to add.
/// All are defined by [`CGP_FIELD_CRATE`].
pub const DATA_DERIVES: &[(&str, &str)] = &[
    ("HasFields", HAS_FIELDS_DERIVE),
    ("HasFieldsRef", HAS_FIELDS_DERIVE),
    ("HasExtractor", EXTRACT_FIELD_DERIVE),
    ("HasExtractorRef", EXTRACT_FIELD_DERIVE),
    ("HasExtractorMut", EXTRACT_FIELD_DERIVE),
    ("HasBuilder", BUILD_FIELD_DERIVE),
    ("IntoBuilder", BUILD_FIELD_DERIVE),
    (FROM_VARIANT_TRAIT, FROM_VARIANT_DERIVE),
];

/// The derive that implements the field list of a struct or an enum.
pub const HAS_FIELDS_DERIVE: &str = "HasFields";

/// The derive that implements the extractor of an enum.
pub const EXTRACT_FIELD_DERIVE: &str = "ExtractField";

/// The derive that implements the builder of a struct.
pub const BUILD_FIELD_DERIVE: &str = "BuildField";

/// The derive that implements constructing an enum from a variant.
pub const FROM_VARIANT_DERIVE: &str = "FromVariant";

/// The marker supertrait (defined by [`CGP_FIELD_CRATE`]) of a field step that `#[builder]`
/// generates, `IsFieldBuilderStep<Tag>`, whose argument is the field's tag.
pub const IS_FIELD_BUILDER_STEP_TRAIT: &str = "IsFieldBuilderStep";

/// The marker supertrait (defined by [`CGP_FIELD_CRATE`]) of a record step that `#[builder]`
/// generates, `IsRecordBuilderStep<Record>`, whose argument is the record the step inserts.
pub const IS_RECORD_BUILDER_STEP_TRAIT: &str = "IsRecordBuilderStep";

/// The marker supertrait (defined by [`CGP_FIELD_CRATE`]) of a composite step that
/// `#[cgp_builder]` generates.
pub const IS_COMPOSITE_BUILDER_STEP_TRAIT: &str = "IsCompositeBuilderStep";

/// `cgp-field`'s `BuildField<Tag>`, which a field step's blanket impl bounds with the field's
/// `Value`.
pub const BUILD_FIELD_TRAIT: &str = "BuildField";
