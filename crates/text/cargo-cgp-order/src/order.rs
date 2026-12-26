//! The canonical order the emitter decides and emits diagnostics in.
//!
//! rustc type-checks items on several threads, so the order diagnostics arrive in varies between
//! runs. The emitter therefore processes and prints them in an order that depends only on each
//! diagnostic: by its primary span, an inner span before the span around it, then by its code, its
//! message, the macro calls that wrote the span, and the rest of its content. The emitter reads
//! each key off a diagnostic ([`OrderKey`]); the comparison lives here, so it is tested without a
//! compiler.

use std::cmp::Ordering;

use cargo_cgp_byte_range::ByteRange;

/// Where a diagnostic's primary span sits: its file's name and its bytes within that file. The
/// offsets are the file's own, never the source map's global positions, since a dependency's file
/// enters the source map whenever a span from it is first decoded, which under threads happens in
/// any order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpanPlace {
    /// The file's name, as the compiler displays it.
    pub file: String,
    /// The span's bytes, as offsets from the start of the file.
    pub range: ByteRange,
}

/// A diagnostic's place in the canonical order.
///
/// Two keys compare equal when neither diagnostic has a span, whatever their content, so a stable
/// sort keeps such diagnostics in the order they arrived. rustc's closing lines, such as the "For
/// more information about this error" footer, carry no span and come in a fixed order. A batch
/// that rustc's threads may have produced in any order is sorted with [`Spanless::ByContent`]
/// instead, which orders those keys by their content.
#[derive(Debug, Clone)]
pub struct OrderKey {
    /// The primary span's place, or `None` for a diagnostic without a span.
    pub place: Option<SpanPlace>,
    /// The error code, such as `E0277`.
    pub code: Option<String>,
    /// The main message.
    pub message: String,
    /// The macro calls that wrote the primary span, the outermost first; empty for a span that no
    /// macro wrote, and without a span. Two calls of one macro give errors at one `place`, which
    /// print differently by the call alone.
    pub calls: Vec<SpanPlace>,
    /// The rest of the diagnostic's content, each part as a string that holds no global position:
    /// its span labels, its children, its suggestions, its message arguments, its level, its lint,
    /// its children's span labels, its suggestions' styles, applicability, and variants, every
    /// part of its main message with its style, its children's message styles, the emission site
    /// and long-type file rustc can print, and the macro calls behind each span but the primary
    /// one. Two diagnostics with a span tie only when they print the same, so their order cannot
    /// change the output.
    pub detail: Vec<String>,
}

impl Ord for OrderKey {
    /// A diagnostic with a span before one without; then by file name; then an inner span before
    /// an enclosing one and an earlier span before a later one, which ordering by the span's end
    /// and then by its start, reversed, gives at once; then by code, then by message, then by
    /// the macro calls, then by detail.
    ///
    /// Property: for all spans `a` and `b` in one file, when `b.contains(a)` and `a != b`, the key
    /// at `a` comes first; when `a.hi <= b.lo` and neither contains the other, the key at `a` comes
    /// first.
    ///
    /// Property: for all keys that differ in `calls` and `detail` alone, the first call that
    /// differs decides, by its file, then its start, then its end, as numbers.
    fn cmp(&self, other: &Self) -> Ordering {
        match (&self.place, &other.place) {
            (None, None) => Ordering::Equal,
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (Some(a), Some(b)) => a
                .file
                .cmp(&b.file)
                .then(a.range.hi.cmp(&b.range.hi))
                .then(b.range.lo.cmp(&a.range.lo))
                .then_with(|| self.code.cmp(&other.code))
                .then_with(|| self.message.cmp(&other.message))
                .then_with(|| cmp_calls(&self.calls, &other.calls))
                .then_with(|| self.detail.cmp(&other.detail)),
        }
    }
}

/// The order of two lists of macro calls: the first call that differs decides, by its file, then
/// its start, then its end; a list comes before a longer one that starts with it. It is no order
/// of [`SpanPlace`] itself, since [`OrderKey::place`] compares by another rule.
fn cmp_calls(a: &[SpanPlace], b: &[SpanPlace]) -> Ordering {
    a.iter()
        .map(in_source_order)
        .cmp(b.iter().map(in_source_order))
}

/// The parts of a macro call's place that [`cmp_calls`] compares, in their order.
fn in_source_order(call: &SpanPlace) -> (&str, u32, u32) {
    (&call.file, call.range.lo, call.range.hi)
}

impl PartialOrd for OrderKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for OrderKey {
    /// Equal exactly when [`Ord::cmp`] says so, so two diagnostics without a span are equal.
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for OrderKey {}

impl OrderKey {
    /// [`Ord::cmp`], except that two keys without a span compare by code, then message, then
    /// calls, then detail, rather than as equal.
    ///
    /// Property: for all keys `a` and `b` of which one has a span, `a.cmp_by_content(b) ==
    /// a.cmp(b)`; for two keys without a span, it is the lexicographic order of `(code, message,
    /// calls, detail)`.
    pub fn cmp_by_content(&self, other: &Self) -> Ordering {
        match (&self.place, &other.place) {
            (None, None) => self
                .code
                .cmp(&other.code)
                .then_with(|| self.message.cmp(&other.message))
                .then_with(|| cmp_calls(&self.calls, &other.calls))
                .then_with(|| self.detail.cmp(&other.detail)),
            _ => self.cmp(other),
        }
    }
}

/// How [`sort_by_order_key`] orders the diagnostics without a span.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spanless {
    /// In the order they arrived, as rustc's closing lines must stay ([`Ord::cmp`]).
    InArrivalOrder,
    /// By their content ([`OrderKey::cmp_by_content`]), for a batch whose arrival order varies
    /// with rustc's threads.
    ByContent,
}

/// `items` with those `preferred` holds for first, each part keeping its order.
///
/// The emitter processes a batch in this order with `preferred` marking the diagnostics at a
/// `check_components!` entry, so of the copies of one mistake, which the de-duplication ledger
/// keeps the first of, the check's copy is the one kept. Being a check entry is a fact about the
/// diagnostic, so the choice does not depend on the order rustc produced the copies in.
///
/// Postcondition: the result is a permutation of `items` in which every preferred item comes before
/// every other, and two items that are both preferred, or both not, keep their relative order.
pub fn preferred_first<T>(items: Vec<T>, preferred: impl Fn(&T) -> bool) -> Vec<T> {
    let (mut first, rest): (Vec<T>, Vec<T>) = items.into_iter().partition(|item| preferred(item));
    first.extend(rest);
    first
}

/// `items` sorted by the key `key_of` gives each, keeping items with equal keys in their order;
/// `spanless` says how the keys without a span compare.
///
/// Postcondition: the result is a permutation of `items`, sorted by `key_of` under the comparison
/// `spanless` names, and two items whose keys that comparison makes equal keep their relative
/// order.
pub fn sort_by_order_key<T>(
    items: Vec<T>,
    key_of: impl Fn(&T) -> OrderKey,
    spanless: Spanless,
) -> Vec<T> {
    let mut keyed: Vec<(OrderKey, T)> = items
        .into_iter()
        .map(|item| (key_of(&item), item))
        .collect();
    // `sort_by` is stable, so equal keys keep their order.
    match spanless {
        Spanless::InArrivalOrder => keyed.sort_by(|a, b| a.0.cmp(&b.0)),
        Spanless::ByContent => keyed.sort_by(|a, b| a.0.cmp_by_content(&b.0)),
    }
    keyed.into_iter().map(|(_, item)| item).collect()
}
