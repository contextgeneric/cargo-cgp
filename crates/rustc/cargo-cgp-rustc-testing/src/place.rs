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
    span_at(tcx, at, text)
}

/// The place of the last `text` in the program that `tcx` was compiled from, whose whole text is
/// `source`. It suits a text such as a name, which stands at the use that a test is about and
/// before that at its declaration.
///
/// # Panics
///
/// Panics when `source` does not hold `text`.
pub fn last_place_of(tcx: TyCtxt<'_>, source: &str, text: &str) -> Span {
    let at = source
        .rfind(text)
        .unwrap_or_else(|| panic!("the source holds no `{text}`"));
    span_at(tcx, at, text)
}

/// The place of `text`, which stands at the byte `at` of the program's source.
fn span_at(tcx: TyCtxt<'_>, at: usize, text: &str) -> Span {
    // The root module starts at its first item, which white space can come before.
    let root = tcx.hir_root_module().spans.inner_span.lo();
    let start = tcx.sess.source_map().lookup_source_file(root).start_pos;
    let offset = |bytes: usize| start + BytePos(u32::try_from(bytes).expect("a short source"));
    Span::with_root_ctxt(offset(at), offset(at + text.len()))
}
