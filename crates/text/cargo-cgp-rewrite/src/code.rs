//! The code of the headline that this crate words. See
//! `cgp-knowledge-base/cargo-cgp/error-code.md`.

/// `CGP-E002`: the provider trait behind a component is not implemented for a provider. Stamped on
/// a resolved failure whose anchor records that provider (a `#[check_providers(...)]` entry, or a
/// provider's own method called directly), and by the text rewrite on a declined `IsProviderFor`
/// bound.
pub const PROVIDER_TRAIT_UNIMPLEMENTED: &str = "CGP-E002";
