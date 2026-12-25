//! The codes of the traits that a provider uses in the wrong place. See
//! `cgp-knowledge-base/cargo-cgp/error-code.md`.

/// `CGP-E032`: a `#[cgp_impl]` header names the component's consumer trait where its provider
/// trait belongs. The Rust code stays `E0107`.
pub const CONSUMER_TRAIT_IN_PROVIDER_IMPL: &str = "CGP-E032";

/// `CGP-E033`: `#[cgp_impl]` is applied to a trait that is not a CGP component at all, so there is
/// no provider trait to implement. The Rust code stays `E0107`.
pub const NON_CGP_TRAIT_IN_CGP_IMPL: &str = "CGP-E033";

/// `CGP-E034`: a higher-order provider's inner-provider bound (usually written through
/// `#[use_provider]`) names the component's consumer trait where its provider trait belongs. The
/// Rust code stays `E0107`.
pub const CONSUMER_TRAIT_IN_PROVIDER_BOUND: &str = "CGP-E034";

/// `CGP-E037`: `#[uses(…)]` names a component's provider trait where a dependency names its
/// consumer trait. The Rust code stays `E0107`.
pub const PROVIDER_TRAIT_IN_USES: &str = "CGP-E037";

/// `CGP-E039`: a provider trait is implemented for a provider struct by a plain `impl`, without
/// `#[cgp_provider]` or `#[cgp_impl]`, so the provider has no `IsProviderFor` impl and fails the
/// provider trait's own supertrait. The Rust code stays `E0277`.
pub const PROVIDER_IMPL_WITHOUT_MACRO: &str = "CGP-E039";
