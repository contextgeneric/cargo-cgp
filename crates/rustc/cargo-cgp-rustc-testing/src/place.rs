//! Where a text stands in a program.

use rustc_middle::ty::TyCtxt;
use rustc_span::{BytePos, Span};

/// The place of `text` in the program that `tcx` was compiled from, whose whole text is `source`.
///
/// # Panics
///
/// Panics unless `source` holds `text` once.
pub fn place_of(tcx: TyCtxt<'_>, source: &str, text: &str) -> Span {
    let mut found = source.match_indices(text).map(|(at, _)| at);
    let at = found
        .next()
        .unwrap_or_else(|| panic!("the source holds no `{text}`"));
    assert_eq!(found.next(), None, "the source holds one `{text}`");
    let start = tcx.hir_root_module().spans.inner_span.lo();
    let offset = |bytes: usize| start + BytePos(u32::try_from(bytes).expect("a short source"));
    Span::with_root_ctxt(offset(at), offset(at + text.len()))
}
