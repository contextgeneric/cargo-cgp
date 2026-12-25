//! The codes of the causes in a bound. See `cgp-knowledge-base/cargo-cgp/error-code.md`.

/// `CGP-E116`: an associated type the owner supplies differs from the one required, the tree's face
/// of `CGP-E005`.
pub const DEP_ASSOC_TYPE_MISMATCH: &str = "CGP-E116";

/// `CGP-E117`: an ordinary trait bound that does not hold, worded as the compiler words it
/// (`the trait bound \`f64: Eq\` is not satisfied`).
pub const DEP_ORDINARY_BOUND: &str = "CGP-E117";

/// `CGP-E129`: a consumer-trait method called on a type parameter its generic item does not bound
/// by the consumer trait, `the type parameter \`T\` of \`f\` is not bounded by \`Trait\``.
pub const DEP_UNBOUNDED_PARAMETER: &str = "CGP-E129";
