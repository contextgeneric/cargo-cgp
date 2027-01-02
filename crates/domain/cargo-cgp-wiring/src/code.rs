//! The codes of the causes in a context's wiring or a provider's table. See
//! `cgp-knowledge-base/cargo-cgp/error-code.md`.

/// `CGP-E113`: the context wires no provider for a component, or terminates no redirect path.
pub const DEP_MISSING_DELEGATE_ENTRY: &str = "CGP-E113";

/// `CGP-E114`: a provider's own delegation table (an aggregate provider, or a `UseDelegate` or
/// `UseInputDelegate` dispatch table) has no entry for a key it is asked to resolve. Distinct from
/// [`DEP_MISSING_DELEGATE_ENTRY`], whose table is the context.
pub const DEP_MISSING_DISPATCH_ENTRY: &str = "CGP-E114";
