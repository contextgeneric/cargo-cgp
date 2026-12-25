//! The codes of the requirements and abstract types that a definition does not declare. See
//! `cgp-knowledge-base/cargo-cgp/error-code.md`.

/// `CGP-E035`: an abstract type is used in a CGP definition (`Self::Error`, or a bare `Error`) that
/// does not import it with `#[use_type(…)]`, so the generated context carries no bound declaring
/// it. The Rust code stays `E0220` (or `E0425` for the bare name).
pub const ABSTRACT_TYPE_NOT_IMPORTED: &str = "CGP-E035";

/// `CGP-E036`: a `#[cgp_impl]` provider does not declare a bound its provider trait requires of
/// the context (from the component's `#[extend(…)]` or `#[use_type(…)]`, its supertraits, or its
/// `where` clause). The Rust code stays `E0277`.
pub const UNDECLARED_REQUIREMENT: &str = "CGP-E036";
