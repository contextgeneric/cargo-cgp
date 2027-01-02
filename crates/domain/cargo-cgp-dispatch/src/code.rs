//! The codes of the causes in the payload of a dispatched variant. See
//! `cgp-knowledge-base/cargo-cgp/error-code.md`.

/// `CGP-E130`: a payload of an enum's variant, or a fieldless variant, without the trait a
/// `#[cgp_auto_dispatch]` trait's walk dispatches to it,
/// `the payload \`Square\` of the variant \`Square\` does not implement \`HasArea\``.
pub const DEP_PAYLOAD_WITHOUT_TRAIT: &str = "CGP-E130";
