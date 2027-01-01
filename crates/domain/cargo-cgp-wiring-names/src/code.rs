//! The codes of the wiring names that do not resolve. See
//! `cgp-knowledge-base/cargo-cgp/error-code.md`.

/// `CGP-E038`: `#[cgp_impl(Provider)]` names a provider struct that is never declared, where
/// `#[cgp_impl(new Provider)]` declares it. The Rust code stays `E0425`.
pub const CGP_IMPL_PROVIDER_NOT_DECLARED: &str = "CGP-E038";

/// `CGP-E040`: a wiring key names a consumer trait where its component belongs. The Rust code stays
/// `E0782`.
pub const CONSUMER_TRAIT_AS_KEY: &str = "CGP-E040";

/// `CGP-E041`: a wiring key, or the component a `#[cgp_impl]` or `#[cgp_provider]` header derives
/// from its provider trait, names a component that exists but is not in scope where it is named.
/// The name of an abstract type in a `type` statement counts too, whose key has it as a short name.
/// Another crate can also hold the key back, as one that exports the provider trait without its
/// key. The Rust code stays `E0425`.
pub const COMPONENT_NOT_IMPORTED: &str = "CGP-E041";

/// `CGP-E042`: a wiring key names no component, and the name points at a consumer trait whose
/// component is named differently, or is close to a component's name, or in a `type` statement to
/// an abstract type's. The Rust code stays `E0425`.
pub const KEY_NAMES_NO_COMPONENT: &str = "CGP-E042";

/// `CGP-E043`: a wiring value names a provider that is never declared. The Rust code stays
/// `E0425`.
pub const PROVIDER_NOT_DECLARED: &str = "CGP-E043";

/// `CGP-E044`: a type written inside a wiring entry's `@`-path (a key, or a redirect's value) is
/// never declared. The Rust code stays `E0425`.
pub const PATH_TYPE_NOT_DECLARED: &str = "CGP-E044";

/// `CGP-E063`: a `type` statement of a wiring table names something else than the key of an
/// abstract type: another type, the component of another kind, or a trait. The Rust code stays
/// `E0277`, or `E0782` for a trait.
pub const STATEMENT_ON_OTHER_KEY: &str = "CGP-E063";

/// `CGP-E070`: a `#[cgp_impl]` or `#[cgp_provider]` header derives its component from the provider
/// trait's name as written, and that name is not the component's: the trait is imported under
/// another name, the component's `name:` renames its key or gives it parameters, or another struct
/// has the derived name. The Rust code stays `E0425`, `E0726` for a struct without its lifetimes,
/// `E0107` for one without its other arguments, or `E0277` for a provider that is marked for
/// another struct.
pub const DERIVED_COMPONENT_NAME: &str = "CGP-E070";
