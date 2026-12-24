//! Recognizing a type that is wired where a provider was expected.

use cargo_cgp_cause::{UnimplementedProviderRecognizer, UnimplementedProviderRecognizerComponent};
use cgp::prelude::*;

use crate::diagnosis::leaf::NotAProvider;

/// Recognizes a type wired where a provider was expected by its name.
#[cgp_impl(new RecognizeNotAProvider)]
impl UnimplementedProviderRecognizer<NotAProvider> {
    fn is_unimplemented_provider(&self, cause: &NotAProvider, provider: &str) -> bool {
        cause.provider == provider
    }
}
