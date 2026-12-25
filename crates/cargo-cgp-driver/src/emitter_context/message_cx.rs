//! The context over which the messages of one diagnostic are post-processed.

use cargo_cgp_emitter::KnowsCrateFacts;
use cargo_cgp_missing_field::RewordMissingField;
use cargo_cgp_postprocess::{HasAmbiguousNames, MessageCxBuilder, MessageCxBuilderComponent};
use cargo_cgp_resugar_text::{ResugarLists, ResugarPath, ResugarSymbol};
use cargo_cgp_strip_paths::AmbiguousNames;
use cargo_cgp_text_pass::{EachPass, Origin, TextPassComponent};
use cgp::prelude::*;

/// What the emitter knows while it post-processes one diagnostic. Each pass reads the fields it
/// needs.
#[derive(HasField)]
pub struct MessageCx<'a> {
    /// Who built the diagnostic.
    pub origin: Origin,
    /// Whether the diagnostic shows the program's context implementing `HasField` for a field.
    pub has_field_impls: bool,
    /// The type names that name more than one item, which outlive the diagnostic.
    pub ambiguous: &'a AmbiguousNames,
}

impl HasAmbiguousNames for MessageCx<'_> {
    fn ambiguous_names(&self) -> &AmbiguousNames {
        self.ambiguous
    }
}

delegate_components! {
    <'a> MessageCx<'a> {
        // Each pass reads the text that the one before it left, so the order is behavior.
        TextPassComponent: EachPass<Product![
            ResugarSymbol,
            ResugarPath,
            ResugarLists,
            RewordMissingField,
        ]>,
    }
}

check_components! {
    <'a> MessageCx<'a> {
        TextPassComponent,
    }
}

/// Builds a [`MessageCx`] with the ambiguous names that the emitter's context knows for a
/// diagnostic of its origin ([`KnowsCrateFacts`]).
#[cgp_impl(new BuildMessageCx)]
#[uses(KnowsCrateFacts)]
impl<'a> MessageCxBuilder<'a> {
    type MessageCx = MessageCx<'a>;

    fn message_cx(&'a self, origin: Origin, has_field_impls: bool) -> MessageCx<'a> {
        MessageCx {
            origin,
            has_field_impls,
            ambiguous: self.ambiguous_names(origin),
        }
    }
}
