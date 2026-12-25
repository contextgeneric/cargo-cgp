//! The codes of the causes in what a component is wired to. See
//! `cgp-knowledge-base/cargo-cgp/error-code.md`.

/// `CGP-E115`: a type wired where a provider was expected does not implement the provider trait at
/// all, so the fix is to wire an actual provider, not to add an entry.
pub const DEP_NOT_A_PROVIDER: &str = "CGP-E115";

/// `CGP-E127`: a provider that implements the provider trait for other arguments than the wiring
/// gives it, `\`P\` implements \`Trait\` only for \`A\`, not \`B\``.
pub const DEP_PROVIDER_FOR_OTHER_ARGUMENTS: &str = "CGP-E127";

/// `CGP-E128`: a component the context wires through a hand-written `DelegateComponent` impl with
/// no `IsProviderFor` impl beside it, `the wiring of \`C\` on \`X\` has no \`IsProviderFor\` impl`.
pub const DEP_WIRING_WITHOUT_PROVIDER_FOR: &str = "CGP-E128";
