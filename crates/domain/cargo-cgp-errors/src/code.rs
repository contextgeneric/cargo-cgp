//! The codes of the causes in a source error. See `cgp-knowledge-base/cargo-cgp/error-code.md`.

/// `CGP-E132`: a source error that an error raiser dispatches on its `ErrorImplKind`, which the
/// type lacks, `\`ConfigError\` has no error kind: it does not implement \`core::error::Error\``.
pub const DEP_SOURCE_WITHOUT_ERROR_KIND: &str = "CGP-E132";
