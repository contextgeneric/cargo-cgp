//! Merging a diagnostic the compiler reports twice.
//!
//! rustc reports some CGP errors a second time with the same code and message: at the same caret,
//! with a note renamed or dropped, when it checks one requirement once for each item a macro
//! generated, or at a second caret on the same line, when it checks a call's bound once for the
//! call and once for an argument. The two blocks state one mistake, so they are merged into one at
//! the earlier block's position, written as the block that says more, the earlier on a tie, so the
//! fuller notes survive whichever block arrived first. A caret the merged block already covers,
//! such as the whole call around its method name, adds nothing; one elsewhere on the line is kept
//! as a secondary caret labelled [`COALESCED_SITE_LABEL`], so no location is lost.
//!
//! Two errors on one line can also share a headline and be about different types, as two `?` on
//! errors that do not convert are, or two calls that need a trait with a message of its own. What
//! differs then stands in a label or a note, so [`says_the_same`] compares these too. Where the
//! tool worded the headline, a `help` can hold it, such as the arguments of the trait to declare.
//!
//! Two calls of one macro of the program can give the same error at one place of its body. Each
//! call is then a mistake of its own, and the block names the call, so neither is merged.

use std::ops::Range;

use cargo_cgp_coded_header::carries_class_code;
use cargo_cgp_plan::COALESCED_SITE_LABEL;
use cargo_cgp_rustc_diag::{
    adds_no_child_text, adds_no_help_text, main_message_text, message_signature, primary_labels,
};
use rustc_errors::{DiagInner, DiagMessage};
use rustc_span::source_map::SourceMap;
use rustc_span::{BytePos, Span};

/// `diags` with each repeat of an earlier diagnostic merged into it: the same level and code, with
/// a primary caret on the same line of the same file, where both say the same. A diagnostic
/// without a code is no repeat, and neither is one that another call of a macro wrote. The merged
/// block sits at the earlier one's position and is the one that says more, the earlier on a tie.
pub fn merge_repeats(diags: Vec<DiagInner>, source_map: &SourceMap) -> Vec<DiagInner> {
    let mut kept: Vec<DiagInner> = Vec::with_capacity(diags.len());
    for diag in diags {
        let Some(caret) = diag.span.primary_span() else {
            kept.push(diag);
            continue;
        };
        let earlier = kept.iter_mut().find(|earlier| {
            earlier.level() == diag.level()
                && earlier.code.is_some()
                && earlier.code == diag.code
                && says_the_same(earlier, &diag)
                && macro_call(earlier) == macro_call(&diag)
                && earlier
                    .span
                    .primary_span()
                    .is_some_and(|first| same_line(source_map, first, caret))
        });
        let Some(earlier) = earlier else {
            kept.push(diag);
            continue;
        };
        // Keep the fuller notes: the later block takes the earlier one's place when it says more,
        // and the earlier one's caret is then the one to label.
        let mut diag = diag;
        if says_more(&diag, earlier) {
            std::mem::swap(earlier, &mut diag);
            // The carets earlier merges labelled on the block now replaced move to the new base.
            for label in diag.span.span_labels() {
                let merged = matches!(
                    &label.label,
                    Some(DiagMessage::Str(text)) if text == COALESCED_SITE_LABEL
                );
                if merged && !label.is_primary {
                    earlier
                        .span
                        .push_span_label(label.span, COALESCED_SITE_LABEL);
                }
            }
        }
        let Some(caret) = diag.span.primary_span() else {
            continue;
        };
        let shown = earlier
            .span
            .span_labels()
            .iter()
            .any(|label| label.span.overlaps(caret));
        if !shown {
            earlier.span.push_span_label(caret, COALESCED_SITE_LABEL);
        }
    }
    kept
}

/// Whether `earlier` and `later` state one mistake. Their messages are one plain string. For the
/// headline of an error class, their notes and helps have the same texts too. For any other, the
/// labels at their primary carets agree, and one has no note or help that the other lacks. At one
/// caret, the helps alone count. The notes say which generated item led to the mistake, and a help
/// names the type that lacks a trait. A caret inside a macro counts as another one in each call of
/// the macro.
fn says_the_same(earlier: &DiagInner, later: &DiagInner) -> bool {
    let Some(message) = main_message_text(earlier) else {
        return false;
    };
    if main_message_text(later) != Some(message) {
        return false;
    }
    if carries_class_code(message) {
        return message_signature(earlier) == message_signature(later);
    }
    let adds_nothing = if place(earlier) == place(later) {
        adds_no_help_text
    } else {
        adds_no_child_text
    };
    primary_labels(earlier) == primary_labels(later)
        && (adds_nothing(earlier, later) || adds_nothing(later, earlier))
}

/// Whether `later` says more than `earlier`: it has a note or help that `earlier` lacks, and lacks
/// none itself. Where each has one of its own, or neither has, the number of them decides.
fn says_more(later: &DiagInner, earlier: &DiagInner) -> bool {
    match (
        adds_no_child_text(earlier, later),
        adds_no_child_text(later, earlier),
    ) {
        (true, false) => true,
        (false, true) => false,
        _ => later.children.len() > earlier.children.len(),
    }
}

/// The call of the macro whose body holds the primary caret of `diag`. Of nested calls it is the
/// outermost one, the only one that the compiler shows, so two errors that differ in an inner call
/// print alike. `None` for a caret that the program has outside of a macro, or inside the call
/// itself, as it has the tokens that it gives to a macro of `cgp`.
fn macro_call(diag: &DiagInner) -> Option<Range<BytePos>> {
    let caret = diag.span.primary_span()?.data();
    let call = caret.span().source_callsite().data();
    let is_in_call = call.lo <= caret.lo && caret.hi <= call.hi;
    (!is_in_call).then_some(call.lo..call.hi)
}

/// The primary caret of `diag`, without the item that an incremental compilation marks it with,
/// since rustc can report one mistake once for each of two items that share a place.
fn place(diag: &DiagInner) -> Option<Span> {
    diag.span.primary_span().map(|span| span.with_parent(None))
}

/// Whether `a` and `b` start on the same line of the same file.
fn same_line(source_map: &SourceMap, a: Span, b: Span) -> bool {
    let (a, b) = (
        source_map.lookup_char_pos(a.lo()),
        source_map.lookup_char_pos(b.lo()),
    );
    a.file.name == b.file.name && a.line == b.line
}
