//! The codes of the causes in extensible data. See `cgp-knowledge-base/cargo-cgp/error-code.md`.

/// `CGP-E118`: a field a record builder already holds, set again,
/// `field \`f\` of \`T\` is already set`.
pub const DEP_FIELD_ALREADY_SET: &str = "CGP-E118";

/// `CGP-E119`: fields of a record builder an operation needs set, such as a finalize, but the
/// builder lacks, `field \`f\` of \`T\` is not set`.
pub const DEP_FIELDS_NOT_SET: &str = "CGP-E119";

/// `CGP-E120`: a variant an extensible-data operation names that the enum does not have,
/// `missing variant \`V\` on \`T\``.
pub const DEP_MISSING_VARIANT: &str = "CGP-E120";

/// `CGP-E121`: variants an extractor still holds when it is finalized, which a match must extract
/// first, `variant \`V\` of \`T\` is not extracted`.
pub const DEP_VARIANTS_NOT_EXTRACTED: &str = "CGP-E121";

/// `CGP-E122`: a variant whose payload is not the type an extensible-data operation requires,
/// `variant \`V\` on \`T\` has type \`A\`, but \`B\` is required`.
pub const DEP_VARIANT_TYPE_MISMATCH: &str = "CGP-E122";

/// `CGP-E123`: a type that does not implement a trait a data derive supplies (`HasFields`,
/// `HasExtractor`, `HasBuilder`, `FromVariant`), `\`T\` does not implement \`HasFields\``.
pub const DEP_DATA_TRAIT_UNIMPLEMENTED: &str = "CGP-E123";

/// `CGP-E124`: a variant an extractor has already ruled out, extracted again,
/// `variant \`V\` of \`T\` is already extracted`.
pub const DEP_VARIANT_ALREADY_EXTRACTED: &str = "CGP-E124";

/// `CGP-E125`: a field an optional-builder operation (`set`) needs held as optional, which a core
/// builder holds plainly, `field \`f\` of \`T\` is not optional`.
pub const DEP_FIELD_NOT_OPTIONAL: &str = "CGP-E125";

/// `CGP-E126`: a builder or an extractor given to an operation that needs a trait only the struct
/// or enum itself implements, `an extractor of \`T\` does not implement \`HasExtractor\``.
pub const DEP_PARTIAL_LACKS_DATA_TRAIT: &str = "CGP-E126";

/// `CGP-E133`: fields that an optional builder holds as optional, which an operation needs plainly
/// unset or set, `field \`f\` of \`T\` is held as optional, but has to be unset`.
pub const DEP_FIELDS_ARE_OPTIONAL: &str = "CGP-E133";
