//! Recognizing a type that is wired where a provider was expected.

use cgp::prelude::*;

use crate::diagnosis::cause::{
    UnimplementedProviderRecognizer, UnimplementedProviderRecognizerComponent,
};
use crate::diagnosis::leaf::NotAProvider;

/// Recognizes a type wired where a provider was expected by its name.
#[cgp_impl(new RecognizeNotAProvider)]
impl UnimplementedProviderRecognizer<NotAProvider> {
    fn is_unimplemented_provider(&self, cause: &NotAProvider, provider: &str) -> bool {
        cause.provider == provider
    }
}
