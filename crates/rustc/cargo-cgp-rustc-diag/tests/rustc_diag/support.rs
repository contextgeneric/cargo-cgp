//! A context that post-processes a diagnostic with two of the tool's passes.

use cargo_cgp_missing_field::RewordMissingField;
use cargo_cgp_postprocess::{HasAmbiguousNames, MessageCxBuilder, MessageCxBuilderComponent};
use cargo_cgp_resugar_text::ResugarSymbol;
use cargo_cgp_strip_paths::AmbiguousNames;
use cargo_cgp_text_pass::{EachPass, Origin, TextPassComponent};
use cgp::prelude::*;

/// The context.
pub struct DiagCx;

/// The context of one diagnostic's messages, in a crate without ambiguous names.
#[derive(HasField)]
pub struct MessageCx {
    origin: Origin,
    has_field_impls: bool,
    ambiguous: AmbiguousNames,
}

impl HasAmbiguousNames for MessageCx {
    fn ambiguous_names(&self) -> &AmbiguousNames {
        &self.ambiguous
    }
}

/// Builds a [`MessageCx`].
#[cgp_impl(new BuildMessageCx)]
impl<'a> MessageCxBuilder<'a> {
    type MessageCx = MessageCx;

    fn message_cx(&'a self, origin: Origin, has_field_impls: bool) -> MessageCx {
        MessageCx {
            origin,
            has_field_impls,
            ambiguous: AmbiguousNames::default(),
        }
    }
}

delegate_components! {
    DiagCx {
        MessageCxBuilderComponent: BuildMessageCx,
    }
}

delegate_components! {
    MessageCx {
        TextPassComponent: EachPass<Product![ResugarSymbol, RewordMissingField]>,
    }
}
