//! The codes of the traits and inner providers that a body uses without declaring them. See
//! `cgp-knowledge-base/cargo-cgp/error-code.md`.

/// `CGP-E030`: a CGP trait's method is called in a `#[cgp_fn]` or `#[cgp_impl]` body, but the
/// trait is not declared as a dependency with `#[uses(…)]`. The Rust code stays `E0599`.
pub const UNDECLARED_TRAIT: &str = "CGP-E030";

/// `CGP-E031`: a higher-order provider calls an inner provider (`Inner::method(self)`) that it
/// never imported with `#[use_provider]`. The sibling of [`UNDECLARED_TRAIT`] for an inner
/// provider. The Rust code stays `E0599`.
pub const INNER_PROVIDER_NOT_IMPORTED: &str = "CGP-E031";
