//! Reading a diagnostic's place in the canonical order, and sorting by it.
//!
//! The order itself is rustc-free ([`cargo_cgp_order`]); this module reads its
//! key off a `DiagInner`: the primary span's file and offsets within that file, the code, the main
//! message, the macro calls that wrote the span, and the rest of the diagnostic's content as the
//! detail that breaks the last tie, which `order_detail` reads.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_order::{OrderKey, SpanPlace, Spanless, sort_by_order_key};
use cargo_cgp_rustc_diag::main_message_text;
use rustc_errors::{DiagInner, MultiSpan};
use rustc_span::Span;
use rustc_span::source_map::SourceMap;

use crate::order_detail::detail;

/// The place of `diag` in the canonical order, read against `source_map`. A dummy primary span
/// counts as none.
pub fn order_key(diag: &DiagInner, source_map: &SourceMap) -> OrderKey {
    let message = match main_message_text(diag) {
        Some(text) => text.to_owned(),
        None => format!("{:?}", diag.messages.first()),
    };
    OrderKey {
        place: primary_place(&diag.span, source_map),
        code: diag.code.map(|code| code.to_string()),
        message,
        calls: diag
            .span
            .primary_span()
            .filter(|span| !span.is_dummy())
            .map_or_else(Vec::new, |span| macro_calls(span, source_map)),
        detail: detail(diag, source_map),
    }
}

/// `items` in the canonical order of the diagnostic `diag_of` gives each, items whose diagnostics
/// tie keeping their order; `spanless` says how the diagnostics without a span compare.
pub fn sort_canonically<T>(
    items: Vec<T>,
    diag_of: impl Fn(&T) -> &DiagInner,
    source_map: &SourceMap,
    spanless: Spanless,
) -> Vec<T> {
    sort_by_order_key(items, |item| order_key(diag_of(item), source_map), spanless)
}

/// The place of `span`'s primary span, or `None` when it has none or a dummy one.
fn primary_place(span: &MultiSpan, source_map: &SourceMap) -> Option<SpanPlace> {
    span.primary_span()
        .filter(|span| !span.is_dummy())
        .map(|span| place(span, source_map))
}

/// Where `span` sits: its file's name and its offsets within that file.
pub fn place(span: Span, source_map: &SourceMap) -> SpanPlace {
    let start = source_map.lookup_byte_offset(span.lo());
    let lo = start.pos.0;
    let hi = span.hi().0.saturating_sub(start.sf.start_pos.0).max(lo);
    SpanPlace {
        file: start.sf.name.prefer_local_unconditionally().to_string(),
        range: ByteRange { lo, hi },
    }
}

/// The places of the macro calls that wrote `span`, the outermost first: those that rustc shows
/// below it, which leave out the inner calls of a macro that calls itself.
pub fn macro_calls(span: Span, source_map: &SourceMap) -> Vec<SpanPlace> {
    let mut calls: Vec<SpanPlace> = span
        .macro_backtrace()
        .map(|expansion| expansion.call_site)
        .filter(|call| !call.is_dummy())
        .map(|call| place(call, source_map))
        .collect();
    calls.reverse();
    calls
}
