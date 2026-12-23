//! The provider for a cause that a question is not about.

use cgp::prelude::*;

use crate::diagnosis::cause::{
    UnimplementedProviderRecognizer, UnimplementedProviderRecognizerComponent,
};

/// For a cause that a question is not about: answers no.
pub struct AnswerNo;

#[cgp_impl(AnswerNo)]
impl<Cause> UnimplementedProviderRecognizer<Cause> {
    fn is_unimplemented_provider(&self, _cause: &Cause, _provider: &str) -> bool {
        false
    }
}
