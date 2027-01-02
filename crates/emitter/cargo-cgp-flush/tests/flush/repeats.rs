//! Tests for merging a diagnostic rustc reports twice on one line into its first report.
//!
//! Each test builds its diagnostics over one in-memory source file, so their carets fall on known
//! lines, and checks which blocks survive and how the first one is labelled.

use cargo_cgp_flush::merge_repeats;
use cargo_cgp_plan::COALESCED_SITE_LABEL;
use cargo_cgp_rustc_testing::{with_resolved_tcx, with_source};
use rustc_errors::codes::{E0277, E0308};
use rustc_errors::{DiagInner, DiagMessage, ErrCode, Level, MultiSpan, Style, Subdiag, Sublevel};
use rustc_span::def_id::{DefIndex, LocalDefId};
use rustc_span::source_map::{FilePathMapping, SourceMap};
use rustc_span::{BytePos, FileName, Span, Symbol, create_default_session_globals_then};

/// The source the carets point into. On the first line, `Shape` is bytes 8 to 13, `from_tag` 15
/// to 23, the whole call 8 to 36, and `Circle` 29 to 35; `other` is bytes 46 to 51, on the second.
const SOURCE: &str = "let _ = Shape::from_tag(tag, Circle);\nlet _ = other();\n";
const SHAPE: (u32, u32) = (8, 13);
const FROM_TAG: (u32, u32) = (15, 23);
const CALL: (u32, u32) = (8, 36);
const CIRCLE: (u32, u32) = (29, 35);
const OTHER: (u32, u32) = (46, 51);

const MESSAGE: &str = "the trait bound `Shape: FromTag<CircleTag>` is not satisfied";

/// An error with `code` and `message` at the primary `caret`.
fn error(code: Option<ErrCode>, message: &str, caret: Span) -> DiagInner {
    let mut diag = DiagInner::new(Level::Error, message.to_owned());
    diag.code = code;
    diag.span = MultiSpan::from_span(caret);
    diag
}

/// The spans of `diag` labelled [`COALESCED_SITE_LABEL`].
fn also_required(diag: &DiagInner) -> Vec<Span> {
    diag.span
        .span_labels()
        .into_iter()
        .filter(|label| {
            matches!(&label.label, Some(DiagMessage::Str(text)) if text == COALESCED_SITE_LABEL)
        })
        .map(|label| label.span)
        .collect()
}

// Property: a repeat of an earlier diagnostic (the same level, code, and plain-string message,
//   with a primary caret on the same line of the same file) is merged into it, and a caret the
//   earlier block does not cover becomes a secondary caret labelled `COALESCED_SITE_LABEL`.
#[test]
fn a_repeat_at_another_caret_on_the_line_is_merged_and_labelled() {
    with_source(SOURCE, |map, span| {
        let diags = vec![
            error(Some(E0277), MESSAGE, span(SHAPE)),
            error(Some(E0277), MESSAGE, span(CIRCLE)),
        ];

        let merged = merge_repeats(diags, map);

        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].span.primary_span(), Some(span(SHAPE)));
        assert_eq!(also_required(&merged[0]), vec![span(CIRCLE)]);
    });
}

// Property: a repeat whose caret overlaps a span of the earlier block is merged without a label:
//   the same caret, as when rustc checks a requirement once for each item a macro generated, and
//   the whole call around an earlier caret on its method name.
#[test]
fn a_repeat_at_a_caret_the_first_block_covers_adds_no_label() {
    with_source(SOURCE, |map, span| {
        for (first, repeat) in [(SHAPE, SHAPE), (FROM_TAG, CALL)] {
            let diags = vec![
                error(Some(E0277), MESSAGE, span(first)),
                error(Some(E0277), MESSAGE, span(repeat)),
            ];

            let merged = merge_repeats(diags, map);

            assert_eq!(merged.len(), 1);
            assert_eq!(also_required(&merged[0]), Vec::<Span>::new());
        }
    });
}

/// The places of the name `Fixed` in the items that `program` writes, in the order of its items.
fn with_places_of_fixed(program: &str, check: impl FnOnce(&SourceMap, Vec<Span>) + Send) {
    with_resolved_tcx(program, |tcx| {
        let places = tcx
            .hir_crate_items(())
            .definitions()
            .filter(|&item| tcx.opt_item_name(item.to_def_id()) == Some(Symbol::intern("Fixed")))
            .filter_map(|item| tcx.def_ident_span(item));
        check(tcx.sess.source_map(), places.collect());
    });
}

// Property: of errors at one place in the body of a macro, those of one call are merged, and those
//   of two calls are kept.
// Concern: a block shows the call of the macro that it is about, so a merged one would name the
//   first mistake alone.
// Handled: the call of the macro is compared beside the place.
#[test]
fn the_errors_of_two_macro_calls_are_kept() {
    for (calls, left) in [
        ("write! { First } write! { Second }", 2),
        ("write! { First Second }", 1),
    ] {
        let program = format!(
            "macro_rules! write {{\n\
                 ($($module:ident)*) => {{ $(pub mod $module {{ pub struct Fixed; }})* }};\n\
             }}\n\
             {calls}\n"
        );
        with_places_of_fixed(&program, |map, places| {
            let [first, second] = places[..] else {
                panic!("`{calls}` writes two items");
            };
            assert_eq!(first.lo(), second.lo(), "both are at one place");
            let diags = [first, second].map(|caret| error(Some(E0277), MESSAGE, caret));
            assert_eq!(merge_repeats(diags.to_vec(), map).len(), left, "`{calls}`");
        });
    }
}

// Property: the same error with its caret on another line is not a repeat, so both are kept.
#[test]
fn the_same_error_on_another_line_is_kept() {
    with_source(SOURCE, |map, span| {
        let diags = vec![
            error(Some(E0277), MESSAGE, span(SHAPE)),
            error(Some(E0277), MESSAGE, span(OTHER)),
        ];

        assert_eq!(merge_repeats(diags, map).len(), 2);
    });
}

// Property: an error on the same line that differs from the earlier one in its code, its message,
//   or its level is not a repeat, so both are kept.
#[test]
fn an_error_that_differs_in_its_code_its_message_or_its_level_is_kept() {
    with_source(SOURCE, |map, span| {
        let mut warning = DiagInner::new(Level::Warning(None), MESSAGE.to_owned());
        warning.code = Some(E0277);
        warning.span = MultiSpan::from_span(span(CIRCLE));
        for repeat in [
            error(Some(E0308), MESSAGE, span(CIRCLE)),
            error(Some(E0277), "mismatched types", span(CIRCLE)),
            warning,
        ] {
            let diags = vec![error(Some(E0277), MESSAGE, span(SHAPE)), repeat];

            assert_eq!(merge_repeats(diags, map).len(), 2);
        }
    });
}

// Property (assumed from the module doc, whose repeats carry rustc's code): errors without a code
//   are never merged, even when they repeat on one line.
#[test]
fn an_error_without_a_code_is_kept() {
    with_source(SOURCE, |map, span| {
        let diags = vec![
            error(None, MESSAGE, span(SHAPE)),
            error(None, MESSAGE, span(CIRCLE)),
        ];

        assert_eq!(merge_repeats(diags, map).len(), 2);
    });
}

// Property: errors whose main message is not a plain string (here an inline message) are never
//   merged, since the merge compares plain-string messages only.
#[test]
fn an_error_with_an_inline_message_is_kept() {
    with_source(SOURCE, |map, span| {
        let inline = |caret| {
            let mut diag = DiagInner::new(Level::Error, DiagMessage::Inline(MESSAGE.into()));
            diag.code = Some(E0277);
            diag.span = MultiSpan::from_span(caret);
            diag
        };
        let diags = vec![inline(span(SHAPE)), inline(span(CIRCLE))];

        assert_eq!(merge_repeats(diags, map).len(), 2);
    });
}

// Property: the same error on the same line number of another file is not a repeat, so both are
//   kept.
#[test]
fn the_same_error_on_the_same_line_of_another_file_is_kept() {
    create_default_session_globals_then(|| {
        let map = SourceMap::new(FilePathMapping::empty());
        let shape_at = |name: &str| {
            let file = map.new_source_file(FileName::Custom(name.to_owned()), SOURCE.to_owned());
            let (lo, hi) = SHAPE;
            Span::with_root_ctxt(file.start_pos + BytePos(lo), file.start_pos + BytePos(hi))
        };
        let diags = vec![
            error(Some(E0277), MESSAGE, shape_at("main.rs")),
            error(Some(E0277), MESSAGE, shape_at("lib.rs")),
        ];

        assert_eq!(merge_repeats(diags, &map).len(), 2);
    });
}

/// `error` with `notes` notes.
fn with_notes(diag: DiagInner, notes: usize) -> DiagInner {
    (0..notes).fold(diag, |diag, index| {
        with_note(diag, &format!("note {index}"))
    })
}

// Concern: rustc's order is what makes the earlier block the fuller one, so the other order would
//   merge the notes away.
// Handled: the merged block is the one with more notes, at the earlier block's position.
// Property: for both orders of a repeat pair whose blocks have different note counts, the merged
//   block keeps the larger count and labels the other block's caret.
#[test]
fn a_merged_repeat_keeps_the_fuller_notes_in_either_order() {
    with_source(SOURCE, |map, span| {
        let fuller = || with_notes(error(Some(E0277), MESSAGE, span(SHAPE)), 2);
        let sparser = || with_notes(error(Some(E0277), MESSAGE, span(CIRCLE)), 0);
        for diags in [vec![fuller(), sparser()], vec![sparser(), fuller()]] {
            let merged = merge_repeats(diags, map);
            assert_eq!(merged.len(), 1);
            assert_eq!(merged[0].children.len(), 2, "the fuller notes survive");
            assert_eq!(merged[0].span.primary_span(), Some(span(SHAPE)));
            assert_eq!(also_required(&merged[0]), [span(CIRCLE)]);
        }
    });
}

// Concern: rustc can write one note twice, so the block with more notes can say less.
// Handled: the texts decide, and their number only where neither block says all of the other.
// Property: for both orders of a repeat pair, the merged block is the one that holds every text of
//   the other, also when the other has more notes.
#[test]
fn a_merged_repeat_keeps_the_block_that_says_all() {
    with_source(SOURCE, |map, span| {
        let full = || {
            let bare = error(Some(E0277), MESSAGE, span(SHAPE));
            with_help(with_help(bare, "add a field"), "add an impl")
        };
        let repeating = || {
            let bare = error(Some(E0277), MESSAGE, span(CIRCLE));
            (0..3).fold(bare, |diag, _| with_help(diag, "add a field"))
        };
        for diags in [vec![full(), repeating()], vec![repeating(), full()]] {
            let merged = merge_repeats(diags, map);
            assert_eq!(merged.len(), 1);
            assert_eq!(merged[0].children.len(), 2);
            assert_eq!(merged[0].span.primary_span(), Some(span(SHAPE)));
        }
    });
}

// Property: for a repeat pair with equal note counts, the earlier block is the merged one.
#[test]
fn a_merged_repeat_with_equal_notes_keeps_the_earlier_block() {
    with_source(SOURCE, |map, span| {
        let diags = vec![
            with_notes(error(Some(E0277), MESSAGE, span(SHAPE)), 1),
            with_notes(error(Some(E0277), MESSAGE, span(CIRCLE)), 1),
        ];
        let merged = merge_repeats(diags, map);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].span.primary_span(), Some(span(SHAPE)));
        assert_eq!(also_required(&merged[0]), [span(CIRCLE)]);
    });
}

// Concern: when a fuller later block replaces the earlier one, the carets earlier merges labelled
//   on the replaced block would be lost.
// Handled: those labels move to the new base.
// Property: merging three repeats on one line, the last the fullest, keeps every other caret as a
//   labelled secondary caret.
#[test]
fn a_fuller_late_repeat_keeps_the_carets_merged_before_it() {
    with_source(SOURCE, |map, span| {
        let diags = vec![
            with_notes(error(Some(E0277), MESSAGE, span(SHAPE)), 0),
            with_notes(error(Some(E0277), MESSAGE, span(CIRCLE)), 0),
            with_notes(error(Some(E0277), MESSAGE, span(FROM_TAG)), 2),
        ];
        let merged = merge_repeats(diags, map);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].children.len(), 2);
        let mut labelled = also_required(&merged[0]);
        labelled.sort_by_key(|span| span.lo());
        let primary = merged[0].span.primary_span().expect("a primary caret");
        let mut carets: Vec<Span> = labelled.iter().copied().chain([primary]).collect();
        carets.sort_by_key(|span| span.lo());
        assert_eq!(carets, [span(SHAPE), span(FROM_TAG), span(CIRCLE)]);
    });
}

/// The headline of a class of the tool's own, which leaves out the arguments that its help names.
const CLASS: &str = "[CGP-E031] the inner provider `Inner` is used but not imported";

/// `diag` with one help.
fn with_help(diag: DiagInner, help: &str) -> DiagInner {
    with_child(diag, Sublevel::Help, help)
}

/// `diag` with one note.
fn with_note(diag: DiagInner, note: &str) -> DiagInner {
    with_child(diag, Sublevel::Note, note)
}

/// `diag` with one note or help, as `level` says.
fn with_child(mut diag: DiagInner, level: Sublevel, text: &str) -> DiagInner {
    diag.children.push(Subdiag {
        level,
        messages: vec![(DiagMessage::from(text.to_owned()), Style::NoStyle)],
        span: MultiSpan::new(),
    });
    diag
}

// Concern: a headline leaves out what a help names, so two mistakes on one line can share it, and
//   merging them would lose the second. The headline of a class does so, and one of a step or of
//   rustc can too.
// Handled: errors at two carets are merged only when one says nothing that the other lacks, and
//   two of a class only with equal texts below the headline.
// Property: two errors on one line with one message and a help each are merged when the helps are
//   the same, and kept when they differ. An error of a class is kept beside one without its help.
#[test]
fn errors_at_two_carets_are_merged_only_when_their_helps_agree() {
    let u8_help = "`#[use_provider(Inner: Pairer<u8>)]`";
    let bool_help = "`#[use_provider(Inner: Pairer<bool>)]`";
    let step = "[CGP-E110] `App` is missing a field";
    with_source(SOURCE, |map, span| {
        for message in [CLASS, MESSAGE, step] {
            for (second, left) in [(u8_help, 1), (bool_help, 2)] {
                let diags = vec![
                    with_help(error(Some(E0277), message, span(SHAPE)), u8_help),
                    with_help(error(Some(E0277), message, span(CIRCLE)), second),
                ];
                let merged = merge_repeats(diags, map);
                assert_eq!(merged.len(), left, "{message}: {second}");
            }
        }
        let bare = error(Some(E0277), CLASS, span(SHAPE));
        let helped = with_help(error(Some(E0277), CLASS, span(CIRCLE)), u8_help);
        assert_eq!(merge_repeats(vec![bare, helped], map).len(), 2);
    });
}

/// `diag` with `label` at its primary caret.
fn with_label(mut diag: DiagInner, label: &str) -> DiagInner {
    let caret = diag.span.primary_span().expect("a primary caret");
    diag.span.push_span_label(caret, label.to_owned());
    diag
}

// Concern: rustc's message on `?`, or one that a trait gives itself, names no type, so two errors
//   about different types share it, and merging them would lose the second.
// Handled: the label at the caret names the type there, and two labels that differ keep both.
// Property: two errors with one message on one line and different labels at their primary carets
//   are kept, at two carets and at one, also when neither has a note.
#[test]
fn errors_with_different_labels_are_kept() {
    with_source(SOURCE, |map, span| {
        for second in [CIRCLE, SHAPE] {
            let diags = vec![
                with_label(error(Some(E0277), MESSAGE, span(SHAPE)), "`u8` is wrong"),
                with_label(error(Some(E0277), MESSAGE, span(second)), "`&str` is wrong"),
            ];
            assert_eq!(merge_repeats(diags, map).len(), 2);
        }
    });
}

// Concern: rustc checks one requirement once for each item that a macro generated, and names
//   another trait in a note each time. A call can also fail two bounds at one argument, whose
//   types only a help names, and merging those would lose the second.
// Handled: at one caret, the helps decide, and not the notes.
// Property: two errors with one message, label, and primary caret are merged whatever their notes
//   are, unless each has a help that the other lacks.
#[test]
fn errors_at_one_caret_are_merged_unless_their_helps_differ() {
    with_source(SOURCE, |map, span| {
        let at_shape = |helps: &[&str], note| {
            let labelled = with_label(error(Some(E0277), MESSAGE, span(SHAPE)), "not met");
            let helped = helps
                .iter()
                .fold(labelled, |diag, help| with_help(diag, help));
            with_note(helped, note)
        };
        let (of_a, of_b) = ("not implemented for `A`", "not implemented for `B`");
        for (first, second, left) in [
            (&[][..], &[][..], 1),
            (&[of_a], &[of_a], 1),
            (&[of_a], &[], 1),
            (&[], &[of_a], 1),
            (&[of_a], &[of_a, of_b], 1),
            (&[of_a], &[of_b], 2),
        ] {
            let diags = vec![
                at_shape(first, "required for `X`"),
                at_shape(second, "required for `Y`"),
            ];
            let merged = merge_repeats(diags, map);
            assert_eq!(merged.len(), left, "{first:?}, {second:?}");
        }
    });
}

// Concern: a label can be as general as the message, and one call can be the argument of another,
//   so neither the label nor an overlap of the carets tells two mistakes apart.
// Handled: each error then has a help that the other lacks.
// Property: two errors with one message and one label at carets that overlap are kept when each has
//   a help of its own.
#[test]
fn errors_at_overlapping_carets_with_helps_of_their_own_are_kept() {
    with_source(SOURCE, |map, span| {
        let stored = |caret, help| {
            let labelled = with_label(error(Some(E0277), MESSAGE, span(caret)), "not storable");
            with_help(labelled, help)
        };
        let diags = vec![stored(CIRCLE, "for `&str`"), stored(CALL, "for `bool`")];
        assert_eq!(merge_repeats(diags, map).len(), 2);
    });
}

// Concern: an incremental compilation marks a span with its item, so one caret of two generated
//   items compares as two.
// Handled: the carets are compared without the item.
// Property: two errors with one message, one label, and notes of their own at one place are merged
//   when their carets are marked with different items.
#[test]
fn a_repeat_at_one_place_of_two_items_is_merged() {
    with_source(SOURCE, |map, span| {
        let in_item = |index: u32, note| {
            let item = LocalDefId {
                local_def_index: DefIndex::from_u32(index),
            };
            let caret = span(SHAPE).with_parent(Some(item));
            with_note(error(Some(E0277), MESSAGE, caret), note)
        };
        let merged = merge_repeats(vec![in_item(1, "for `A`"), in_item(2, "for `B`")], map);
        assert_eq!(merged.len(), 1);
    });
}
