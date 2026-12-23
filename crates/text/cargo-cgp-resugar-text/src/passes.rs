//! The resugarings as passes over a message's text, each a provider over a context.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/post-processing.md` for the order they run in.

use cargo_cgp_text_pass::{Origin, TextPass, TextPassComponent};
use cgp::prelude::*;

use crate::resugar_list::resugar_lists;
use crate::resugar_path::resugar_path;
use crate::resugar_symbol::resugar_symbol;

/// Writes `Symbol!("…")` ([`resugar_symbol`]), the form that the other two passes read.
#[cgp_impl(new ResugarSymbol)]
impl TextPass {
    fn recover_text(&self, text: &str) -> Option<String> {
        resugar_symbol(text)
    }
}

/// Writes a path ([`resugar_path`]): bare in a message the tool built, whose sentences name a path
/// that way, and as `Path!(@…)` in one it left alone, where the reader meets the path as a type.
/// It runs before [`ResugarLists`], since a path declines a segment that is a folded list of
/// qualified names.
#[cgp_impl(new ResugarPath)]
impl TextPass {
    fn recover_text(&self, #[implicit] origin: Origin, text: &str) -> Option<String> {
        resugar_path(text, origin == Origin::Untransformed)
    }
}

/// Writes the type-level lists ([`resugar_lists`]).
#[cgp_impl(new ResugarLists)]
impl TextPass {
    fn recover_text(&self, text: &str) -> Option<String> {
        resugar_lists(text)
    }
}
