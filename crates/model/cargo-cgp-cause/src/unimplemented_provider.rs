//! Recognizing the cause that a type is no provider.

use cgp::prelude::*;

/// Recognizing the cause that a provider has no impl of the trait required of it.
#[cgp_component(UnimplementedProviderRecognizer)]
#[prefix(@cargo_cgp.wording in DefaultNamespace)]
#[derive_dispatch]
pub trait CanRecognizeUnimplementedProvider<Cause> {
    /// Whether `cause` is that `provider` has no impl of the provider trait required of it.
    fn is_unimplemented_provider(&self, #[dispatch] cause: &Cause, provider: &str) -> bool;
}
