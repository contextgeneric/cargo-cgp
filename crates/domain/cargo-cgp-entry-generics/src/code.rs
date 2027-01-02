//! The codes of the mistakes in the generic parameters of an entry. See
//! `cgp-knowledge-base/cargo-cgp/error-code.md`.

/// `CGP-E017`: a `for` loop in a wiring table whose key does not use the loop's key variable.
/// Stamped on the `E0207` the unconstrained variable produces.
pub const LOOP_KEY_WITHOUT_VARIABLE: &str = "CGP-E017";

/// `CGP-E018`: a `#[default_impl]` on a provider impl that is generic over a parameter the
/// registration cannot carry. Stamped on the `E0207` the parameter produces in the registration.
pub const GENERIC_DEFAULT_IMPL: &str = "CGP-E018";

/// `CGP-E019`: an entry in a wiring table binds generic parameters its key does not use. Stamped on
/// the `E0207` each parameter produces in the impls the entry lowers to.
pub const ENTRY_PARAMETERS_NOT_IN_KEY: &str = "CGP-E019";
