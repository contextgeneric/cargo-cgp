//! The missing-field reword as a pass over a message's text.

use cargo_cgp_text_pass::{TextPass, TextPassComponent};
use cgp::prelude::*;

use crate::missing_field::rewrite_missing_fields;

/// Rewords an unmet `HasField` bound ([`rewrite_missing_fields`]). The context's field
/// `has_field_impls` holds the fact of the whole diagnostic that the reword needs
/// ([`context_has_hasfield_impls`](crate::context_has_hasfield_impls)).
#[cgp_impl(new RewordMissingField)]
impl TextPass {
    fn recover_text(&self, #[implicit] has_field_impls: bool, text: &str) -> Option<String> {
        rewrite_missing_fields(text, has_field_impls)
    }
}
