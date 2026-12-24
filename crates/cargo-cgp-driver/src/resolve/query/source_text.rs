//! The text of the program at a place, as a fact.

use cargo_cgp_facts::{HasSpanType, SourceTextReader, SourceTextReaderComponent};
use cgp::prelude::*;
use rustc_span::Span;

use crate::resolve::query::HasTcx;

/// Reads the text from the compiler's source map.
#[cgp_impl(new ReadSourceMap)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasSpanType.{Span = Span})]
impl<'tcx> SourceTextReader {
    fn source_text(&self, span: Span) -> Option<String> {
        self.tcx().sess.source_map().span_to_snippet(span).ok()
    }
}
