//! The codes of the causes in a source error. See `cgp-knowledge-base/cargo-cgp/error-code.md`.

/// `CGP-E132`: a type that is asked for its `ErrorImplKind`, as by an error raiser, and lacks one,
/// `\`ConfigError\` has no error kind: it does not implement \`core::error::Error\``.
pub const DEP_SOURCE_WITHOUT_ERROR_KIND: &str = "CGP-E132";
