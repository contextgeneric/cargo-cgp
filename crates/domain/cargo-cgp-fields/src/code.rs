//! The codes of the causes in a struct's field. See `cgp-knowledge-base/cargo-cgp/error-code.md`.

/// `CGP-E110`: a field the wiring reads is absent, `missing field \`f\` on \`T\``.
pub const DEP_MISSING_FIELD: &str = "CGP-E110";

/// `CGP-E111`: a field the struct carries but has not derived `HasField` for.
pub const DEP_UNIMPLEMENTED_ACCESSOR: &str = "CGP-E111";

/// `CGP-E112`: a field present with the wrong type, the tree's face of `CGP-E004`.
pub const DEP_FIELD_TYPE_MISMATCH: &str = "CGP-E112";

/// `CGP-E131`: a field that a bare owned `#[implicit]` argument reads by value through `CopyField`,
/// whose type is not `Copy`,
/// `the field \`f\` of \`T\` is read by value, and \`String\` is not \`Copy\``.
pub const DEP_COPIED_FIELD_NOT_COPY: &str = "CGP-E131";
