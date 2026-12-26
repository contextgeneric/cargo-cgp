//! The codes of the mistakes in a getter trait. See `cgp-knowledge-base/cargo-cgp/error-code.md`.

/// `CGP-E071`: a `#[cgp_auto_getter]` or `#[cgp_getter]` method returns a field by value whose type
/// is not `Copy`, or is so only with a bound that the trait lacks. The macro's `copy_value` call
/// requires `Copy`. The Rust code stays `E0277`.
pub const GETTER_RETURNS_NON_COPY: &str = "CGP-E071";
