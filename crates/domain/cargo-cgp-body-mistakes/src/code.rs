//! The codes of the mistakes in a body that `#[handle_error]` or `#[handle_log]` rewrites. See
//! `cgp-knowledge-base/cargo-cgp/error-code.md`.

/// `CGP-E080`: a `?` in a body that `#[cgp_fn]`, `#[cgp_impl]`, or `#[cgp_module]` lowered
/// converts a foreign error into the context's abstract `Error`, which has no such `From` impl.
/// The Rust code stays `E0277`.
pub const QUESTION_MARK_ON_FOREIGN_ERROR: &str = "CGP-E080";

/// `CGP-E081`: an untyped `.raise_error()` in a `#[handle_error]` body raises a source error type
/// that nothing declares. The Rust code stays `E0277`.
pub const UNTYPED_RAISE_ERROR: &str = "CGP-E081";

/// `CGP-E082`: `.wrap_error()` in a `#[handle_error]` body wraps a `Result` whose error is not the
/// context's abstract `Error`. The Rust code stays `E0308`.
pub const WRAP_ERROR_ON_FOREIGN_ERROR: &str = "CGP-E082";

/// `CGP-E083`: a field of a `#[handle_log]` macro's call has a type that is not a `LogValue`. The
/// Rust code stays `E0277`.
pub const LOG_FIELD_NOT_LOG_VALUE: &str = "CGP-E083";
