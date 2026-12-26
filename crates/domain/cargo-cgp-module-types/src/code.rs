//! The codes of the mistakes in a use of a module's type. See
//! `cgp-knowledge-base/cargo-cgp/error-code.md`.

/// `CGP-E073`: a body takes a type of a `#[cgp_module]` for the item behind it, or that item for
/// the type, and `#[use_type]` does not open the type there. The Rust code stays `E0308`.
pub const MODULE_TYPE_NOT_OPEN: &str = "CGP-E073";

/// `CGP-E074`: a body names a type of a `#[cgp_module]` without its context, which cannot be
/// inferred. The Rust code stays `E0284`.
pub const MODULE_TYPE_WITHOUT_CONTEXT: &str = "CGP-E074";
