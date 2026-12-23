//! A message's context over every pass, with the order that the tool's own has.

use cargo_cgp_missing_field::RewordMissingField;
use cargo_cgp_postprocess::{HasAmbiguousNames, PostprocessFragments as _, PostprocessText as _};
use cargo_cgp_resugar_text::{ResugarLists, ResugarPath, ResugarSymbol};
use cargo_cgp_strip_paths::AmbiguousNames;
use cargo_cgp_text_pass::{EachPass, Origin, TextPassComponent};
use cgp::prelude::*;

/// The context of a message under test.
#[derive(HasField)]
struct TestMessageCx<'a> {
    origin: Origin,
    has_field_impls: bool,
    ambiguous: &'a AmbiguousNames,
}

impl HasAmbiguousNames for TestMessageCx<'_> {
    fn ambiguous_names(&self) -> &AmbiguousNames {
        self.ambiguous
    }
}

delegate_components! {
    <'a> TestMessageCx<'a> {
        TextPassComponent: EachPass<Product![
            ResugarSymbol, ResugarPath, ResugarLists, RewordMissingField,
        ]>,
    }
}

/// `text` post-processed over a context of the other arguments.
pub fn postprocess_message(
    text: &str,
    has_field_impls: bool,
    origin: Origin,
    ambiguous: &AmbiguousNames,
) -> Option<String> {
    let cx = TestMessageCx {
        origin,
        has_field_impls,
        ambiguous,
    };
    cx.postprocess_text(text)
}

/// `fragments` post-processed as one text over a context of the other arguments.
pub fn postprocess_fragments(
    fragments: &[&str],
    has_field_impls: bool,
    origin: Origin,
    ambiguous: &AmbiguousNames,
) -> Option<String> {
    let cx = TestMessageCx {
        origin,
        has_field_impls,
        ambiguous,
    };
    cx.postprocess_fragments(fragments)
}
