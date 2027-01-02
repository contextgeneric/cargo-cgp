//! Tests for reading a diagnostic's place in the canonical order
//! ([`cargo_cgp_emitter::order_key`]) and sorting by it.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_emitter::{order_key, sort_canonically};
use cargo_cgp_order::Spanless;
use cargo_cgp_rustc_testing::{definition_of, with_expanded_tcx};
use rustc_errors::codes::E0277;
use rustc_errors::{
    Applicability, CodeSuggestion, DiagInner, DiagMessage, Level, MultiSpan, Style, Subdiag,
    Sublevel, Substitution, SubstitutionPart, SuggestionStyle, Suggestions,
};
use rustc_span::source_map::{FilePathMapping, SourceMap};
use rustc_span::{BytePos, DUMMY_SP, FileName, Span, create_default_session_globals_then};

/// An `E0277` with `message` at the primary `caret`.
fn error(message: &str, caret: Span) -> DiagInner {
    let mut diag = DiagInner::new(Level::Error, message.to_owned());
    diag.code = Some(E0277);
    diag.span = MultiSpan::from_span(caret);
    diag
}

/// Run `test` with a source map holding a dependency's file and then `main.rs`, and a function
/// that spans a byte range of `main.rs`.
fn with_two_files(test: impl FnOnce(&SourceMap, &dyn Fn(u32, u32) -> Span)) {
    create_default_session_globals_then(|| {
        let map = SourceMap::new(FilePathMapping::empty());
        map.new_source_file(FileName::Custom("dep.rs".to_owned()), "x".repeat(40));
        let file = map.new_source_file(
            FileName::Custom("main.rs".to_owned()),
            "let _ = call(arg);\n".to_owned(),
        );
        let start = file.start_pos;
        let span =
            |lo: u32, hi: u32| Span::with_root_ctxt(start + BytePos(lo), start + BytePos(hi));
        test(&map, &span);
    });
}

// Concern: a dependency's file entering the source map first shifts every global position in
//   `main.rs`, which under threads would make the order depend on which span was decoded first.
// Handled: `order_key` reads the offsets from the start of the span's own file.
// Property: for all spans in a file, the key's range is the span's offsets within that file.
#[test]
fn the_key_reads_offsets_within_the_spans_file() {
    with_two_files(|map, span| {
        let key = order_key(&error("m", span(8, 17)), map);
        let place = key.place.expect("a span has a place");
        assert_eq!(place.range, ByteRange { lo: 8, hi: 17 });
        assert!(place.file.contains("main.rs"), "{}", place.file);
        assert_eq!(key.code.as_deref(), Some("E0277"));
        assert_eq!(key.message, "m");
    });
}

// Property: `sort_canonically` puts a diagnostic at an inner span before the one at the span around
//   it, whatever order they come in, and a diagnostic with a dummy span after both.
#[test]
fn sorting_puts_the_inner_report_first_and_the_spanless_last() {
    with_two_files(|map, span| {
        let arrived = vec![
            error("spanless", DUMMY_SP),
            error("the whole call", span(8, 17)),
            error("the argument", span(13, 16)),
        ];
        let sorted: Vec<String> =
            sort_canonically(arrived, |diag| diag, map, Spanless::InArrivalOrder)
                .iter()
                .map(|diag| format!("{:?}", diag.messages[0].0))
                .collect();
        assert_eq!(
            sorted,
            [
                r#"Str("the argument")"#,
                r#"Str("the whole call")"#,
                r#"Str("spanless")"#
            ]
        );
    });
}

/// `diag` with a note child reading `note`.
fn with_note(mut diag: DiagInner, note: &str) -> DiagInner {
    diag.children.push(Subdiag {
        level: Sublevel::Note,
        messages: vec![(DiagMessage::from(note.to_owned()), Style::NoStyle)],
        span: MultiSpan::new(),
    });
    diag
}

// Concern: two diagnostics at one span with one code and message, which differ only in a child,
//   tie on place, code, and message, so under threads their order would follow arrival, as
//   `merge_repeats` and the flush then would.
// Handled: `order_key` reads the children into the detail.
// Property: for all orders of arrival, `sort_canonically` gives such diagnostics in one order.
#[test]
fn diagnostics_that_differ_in_a_child_sort_the_same_in_either_arrival_order() {
    with_two_files(|map, span| {
        let first = || with_note(error("m", span(8, 17)), "required for `A`");
        let second = || with_note(error("m", span(8, 17)), "required for `B`");
        let notes = |sorted: Vec<DiagInner>| -> Vec<String> {
            sorted
                .iter()
                .map(|diag| format!("{:?}", diag.children[0].messages[0].0))
                .collect()
        };
        let one = notes(sort_canonically(
            vec![first(), second()],
            |d| d,
            map,
            Spanless::InArrivalOrder,
        ));
        let other = notes(sort_canonically(
            vec![second(), first()],
            |d| d,
            map,
            Spanless::InArrivalOrder,
        ));
        assert_eq!(one, other);
        assert_ne!(order_key(&first(), map), order_key(&second(), map));
    });
}

/// The main messages of `diags`, in order.
fn messages(diags: &[DiagInner]) -> Vec<String> {
    diags
        .iter()
        .map(|diag| format!("{:?}", diag.messages[0].0))
        .collect()
}

// Concern: a batch of the analysis's queue can hold two diagnostics with a dummy span, which
//   rustc's threads emit in either order, and the batch would then be processed and printed in
//   that order.
// Handled: the batch sorts with `Spanless::ByContent`, which reads the message into the order.
// Property: for both arrival orders of two diagnostics with a dummy span, `sort_canonically` with
//   `Spanless::ByContent` gives one order; with `Spanless::InArrivalOrder`, as the flush sorts,
//   each keeps its arrival order, so rustc's closing lines stay last in theirs.
#[test]
fn spanless_diagnostics_sort_by_content_in_a_batch_and_keep_their_order_at_the_flush() {
    with_two_files(|map, _| {
        let a = || error("an overflow", DUMMY_SP);
        let b = || error("a cycle", DUMMY_SP);
        let by_content = |arrived: Vec<DiagInner>| {
            messages(&sort_canonically(arrived, |d| d, map, Spanless::ByContent))
        };
        assert_eq!(by_content(vec![a(), b()]), by_content(vec![b(), a()]));
        assert_eq!(
            messages(&sort_canonically(
                vec![a(), b()],
                |d| d,
                map,
                Spanless::InArrivalOrder
            )),
            [r#"Str("an overflow")"#, r#"Str("a cycle")"#]
        );
    });
}

/// The variants `make` builds for `false` and `true`, in the order `sort_canonically` gives them
/// for each of the two arrival orders, and whether their keys differ.
fn order_of(map: &SourceMap, make: impl Fn(bool) -> DiagInner) -> (Vec<bool>, Vec<bool>, bool) {
    let first = |sorted: Vec<(bool, DiagInner)>| sorted.into_iter().map(|(v, _)| v).collect();
    let sort = |items: Vec<(bool, DiagInner)>| {
        sort_canonically(items, |(_, diag)| diag, map, Spanless::InArrivalOrder)
    };
    let one = first(sort(vec![(false, make(false)), (true, make(true))]));
    let other = first(sort(vec![(true, make(true)), (false, make(false))]));
    (
        one,
        other,
        order_key(&make(false), map) != order_key(&make(true), map),
    )
}

// Concern: two diagnostics at one span with one code and message print differently when they
//   differ only in their level, in a child's secondary label, or in a suggestion's style or
//   applicability, which the detail did not read, so a stable sort kept them in arrival order,
//   which varies under threads.
// Handled: `order_key`'s detail reads each of the four.
// Property: for each of the four differences, the two diagnostics have different keys, and
//   `sort_canonically` gives them one order in both arrival orders.
#[test]
fn diagnostics_that_differ_only_in_a_printed_part_sort_the_same_in_either_order() {
    with_two_files(|map, span| {
        let level = |warning: bool| {
            let level = if warning {
                Level::Warning(None)
            } else {
                Level::Error
            };
            let mut diag = DiagInner::new(level, "m");
            diag.code = Some(E0277);
            diag.span = MultiSpan::from_span(span(8, 17));
            diag
        };
        let child_label = |labelled: bool| {
            let mut diag = with_note(error("m", span(8, 17)), "required here");
            let mut child_span = MultiSpan::from_span(span(8, 12));
            if labelled {
                child_span.push_span_label(span(13, 16), "this argument");
            }
            diag.children[0].span = child_span;
            diag
        };
        let suggestion = |style: SuggestionStyle, applicability: Applicability| {
            let mut diag = error("m", span(8, 17));
            diag.suggestions = Suggestions::Enabled(vec![CodeSuggestion {
                substitutions: vec![Substitution {
                    parts: vec![SubstitutionPart {
                        span: span(13, 16),
                        snippet: "x".to_owned(),
                    }],
                }],
                msg: DiagMessage::from("use `x`"),
                style,
                applicability,
            }]);
            diag
        };
        let style = |hidden: bool| {
            let style = if hidden {
                SuggestionStyle::HideCodeInline
            } else {
                SuggestionStyle::ShowCode
            };
            suggestion(style, Applicability::MachineApplicable)
        };
        let applicability = |maybe: bool| {
            let applicability = if maybe {
                Applicability::MaybeIncorrect
            } else {
                Applicability::MachineApplicable
            };
            suggestion(SuggestionStyle::ShowCode, applicability)
        };
        for (part, (one, other, differ)) in [
            ("level", order_of(map, level)),
            ("child label", order_of(map, child_label)),
            ("suggestion style", order_of(map, style)),
            ("applicability", order_of(map, applicability)),
        ] {
            assert!(differ, "{part}: the keys differ");
            assert_eq!(one, other, "{part}: one order in both arrival orders");
        }
    });
}

// Concern: the main message is read only through its first part, and no message's style nor a
//   suggestion's variant boundaries reach the detail, so two diagnostics that print differently in
//   one of those tie and keep arrival order, which varies under threads.
// Handled: `order_key`'s detail reads every main-message part with its style, each child
//   message's style, and each suggestion's variants apart.
// Property: for each of the four differences, the two diagnostics have different keys, and
//   `sort_canonically` gives them one order in both arrival orders.
#[test]
fn diagnostics_that_differ_in_a_later_message_part_or_a_style_sort_the_same_in_either_order() {
    with_two_files(|map, span| {
        let later_part = |second: bool| {
            let mut diag = error("expected ", span(8, 17));
            let rest = if second { "`B`" } else { "`A`" };
            diag.messages
                .push((DiagMessage::from(rest.to_owned()), Style::Highlight));
            diag
        };
        let main_style = |highlighted: bool| {
            let mut diag = error("expected ", span(8, 17));
            let style = if highlighted {
                Style::Highlight
            } else {
                Style::NoStyle
            };
            diag.messages
                .push((DiagMessage::from("`A`".to_owned()), style));
            diag
        };
        let child_style = |highlighted: bool| {
            let mut diag = with_note(error("m", span(8, 17)), "required for `A`");
            if highlighted {
                diag.children[0].messages[0].1 = Style::Highlight;
            }
            diag
        };
        let variants = |split: bool| {
            let part = |lo, hi, text: &str| SubstitutionPart {
                span: span(lo, hi),
                snippet: text.to_owned(),
            };
            let substitutions = if split {
                vec![
                    Substitution {
                        parts: vec![part(8, 12, "a")],
                    },
                    Substitution {
                        parts: vec![part(13, 16, "b")],
                    },
                ]
            } else {
                vec![Substitution {
                    parts: vec![part(8, 12, "a"), part(13, 16, "b")],
                }]
            };
            let mut diag = error("m", span(8, 17));
            diag.suggestions = Suggestions::Enabled(vec![CodeSuggestion {
                substitutions,
                msg: DiagMessage::from("use these"),
                style: SuggestionStyle::ShowCode,
                applicability: Applicability::MachineApplicable,
            }]);
            diag
        };
        for (part, (one, other, differ)) in [
            ("later message part", order_of(map, later_part)),
            ("main message style", order_of(map, main_style)),
            ("child message style", order_of(map, child_style)),
            ("suggestion variants", order_of(map, variants)),
        ] {
            assert!(differ, "{part}: the keys differ");
            assert_eq!(one, other, "{part}: one order in both arrival orders");
        }
    });
}

/// Two calls of `pair`, which calls `item` for each of its two names, so the four functions stand
/// at one place in `item`.
const NESTED_CALLS: &str = "
macro_rules! item {
    ($name:ident) => {
        pub fn $name() {}
    };
}

macro_rules! pair {
    ($first:ident, $second:ident) => {
        item!($first);
        item!($second);
    };
}

pair!(alpha, beta);
pair!(gamma, delta);
";

/// Every order of the indices below four.
fn orders_of_four() -> Vec<[usize; 4]> {
    let mut orders = Vec::new();
    for a in 0..4 {
        for b in 0..4 {
            for c in 0..4 {
                for d in 0..4 {
                    let order = [a, b, c, d];
                    if (0..4).all(|index| order.contains(&index)) {
                        orders.push(order);
                    }
                }
            }
        }
    }
    orders
}

// Concern: the errors that several calls of one macro write have one place, code, and message, so
//   they would keep their arrival order, which varies under threads.
// Handled: `order_key` reads the macro calls behind the primary span, the outermost first.
// Property: for all arrival orders, `sort_canonically` puts such errors in the order of the calls
//   in the source, an outer call before the calls inside it.
#[test]
fn errors_of_several_macro_calls_follow_the_calls_in_every_arrival_order() {
    with_expanded_tcx(NESTED_CALLS, |tcx| {
        let map = tcx.sess.source_map();
        let names = ["alpha", "beta", "gamma", "delta"];
        let spans = names.map(|name| tcx.def_span(definition_of(tcx, name)));
        for span in spans {
            assert_eq!(span.lo(), spans[0].lo(), "the functions share a place");
            assert_eq!(span.hi(), spans[0].hi(), "the functions share a place");
        }
        for arrived in orders_of_four() {
            let items: Vec<(&str, DiagInner)> = arrived
                .iter()
                .map(|&index| (names[index], error("m", spans[index])))
                .collect();
            let sorted: Vec<&str> =
                sort_canonically(items, |(_, diag)| diag, map, Spanless::InArrivalOrder)
                    .into_iter()
                    .map(|(name, _)| name)
                    .collect();
            assert_eq!(sorted, names, "arrived as {arrived:?}");
        }
    });
}

// Concern: rustc shows the macro call of a label, of a note's span, and of an edit too, so two
//   errors whose primary span no macro wrote can differ by such a call alone.
// Handled: the detail reads the calls behind each of these spans.
// Property: for each of the three, `sort_canonically` gives the two errors one order in both
//   arrival orders.
#[test]
fn errors_that_differ_in_the_macro_call_of_another_span_sort_the_same_in_either_order() {
    with_expanded_tcx(NESTED_CALLS, |tcx| {
        let map = tcx.sess.source_map();
        let written = |second: bool| {
            let name = if second { "gamma" } else { "alpha" };
            tcx.def_span(definition_of(tcx, name))
        };
        // A place that no macro wrote.
        let caret = written(false).source_callsite();
        assert!(!caret.from_expansion());
        let label = |second: bool| {
            let mut diag = error("m", caret);
            diag.span.push_span_label(written(second), "here");
            diag
        };
        let note = |second: bool| {
            let mut diag = with_note(error("m", caret), "required here");
            diag.children[0].span = MultiSpan::from_span(written(second));
            diag
        };
        let edit = |second: bool| {
            let mut diag = error("m", caret);
            diag.suggestions = Suggestions::Enabled(vec![CodeSuggestion {
                substitutions: vec![Substitution {
                    parts: vec![SubstitutionPart {
                        span: written(second),
                        snippet: "x".to_owned(),
                    }],
                }],
                msg: DiagMessage::from("use `x`"),
                style: SuggestionStyle::ShowCode,
                applicability: Applicability::MachineApplicable,
            }]);
            diag
        };
        for (part, (one, other, differ)) in [
            ("label", order_of(map, label)),
            ("note", order_of(map, note)),
            ("edit", order_of(map, edit)),
        ] {
            assert!(differ, "{part}: the keys differ");
            assert_eq!(one, other, "{part}: one order in both arrival orders");
        }
    });
}

// Concern: the detail lists the parts of a diagnostic by hand, and a nightly can add a field to
//   `DiagInner`. Its private `level` keeps a pattern from naming every field, so the build would
//   not show the new one, and two diagnostics that differ in it alone would keep arrival order.
// Handled: this test fails when the fields change. Read a new one in `order_detail.rs` when it can
//   reach the output, and then add it here.
// Property: `DiagInner` has only the fields that `order_key` was written against.
#[test]
fn the_key_was_written_against_every_field_of_a_diagnostic() {
    let printed = format!("{:#?}", DiagInner::new(Level::Error, "m"));
    // The pretty form indents the fields of the struct itself by four spaces, and all else deeper.
    let fields: Vec<&str> = printed
        .lines()
        .filter_map(|line| line.strip_prefix("    "))
        .filter(|line| line.starts_with(|first: char| first.is_ascii_lowercase()))
        .filter_map(|line| line.split_once(':'))
        .map(|(field, _)| field)
        .collect();
    assert_eq!(
        fields,
        [
            "level",
            "messages",
            "code",
            "span",
            "children",
            "suggestions",
            "args",
            "is_lint",
            "long_ty_path",
            "emitted_at",
        ]
    );
}
