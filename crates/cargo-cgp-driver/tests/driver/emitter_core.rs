//! Tests for what the emitter's core keeps of a finished diagnostic
//! ([`cargo_cgp_driver::emitter::EmitterCore`]), over a core whose inner emitter is never reached.
//!
//! `tests/driver/pending.rs` holds the decision that the flush makes on the recorded spans and
//! headlines. These tests hold that the tails record the right ones, by settling the buffer as the
//! flush does.

use cargo_cgp_driver::emitter::{
    BufEntry, EmitterCore, HasEmitterType, Resolution, settle_pending,
};
use rustc_errors::emitter::Emitter;
use rustc_errors::{DiagInner, Level, MultiSpan};
use rustc_span::Span;
use rustc_span::source_map::SourceMap;

use crate::driver::source;

/// The calls `make()` and `take()` are bytes 8 to 14 and 24 to 30, each followed by its `?`.
const SOURCE: &str = "let _ = make()?;let _ = take()?;";
const CALL: (u32, u32) = (8, 14);
const TRY: (u32, u32) = (8, 15);
const OTHER_CALL: (u32, u32) = (24, 30);
const OTHER_TRY: (u32, u32) = (24, 31);

/// A failure on a call, as the tool words it.
const FAILURE: &str = "the call fails";
/// rustc's `?`-operator error.
const CASCADE: &str = "the `?` operator can only be applied to values that implement `Try`";

/// A context that only names the type of its core.
struct CoreOnly;

impl HasEmitterType for CoreOnly {
    type InnerEmitter = Unreached;
}

/// The inner emitter of a core that is never flushed.
struct Unreached;

impl Emitter for Unreached {
    fn emit_diagnostic(&mut self, _diag: DiagInner) {
        unreachable!("no test here emits the buffer");
    }

    fn source_map(&self) -> Option<&SourceMap> {
        None
    }
}

fn error(message: &str, caret: Span) -> DiagInner {
    let mut diag = DiagInner::new(Level::Error, message.to_owned());
    diag.span = MultiSpan::from_span(caret);
    diag
}

/// Finish an error that the resolver declined, reworded by the text rewrite or as rustc wrote it.
fn finish(core: &mut EmitterCore<CoreOnly>, message: &str, caret: Span, rewritten: bool) {
    let diag = error(message, caret);
    core.finish(diag.clone(), &diag, Resolution::Declined { rewritten });
}

/// The messages that the flush would print for what `run` finishes on a new core.
fn printed(run: impl FnOnce(&mut EmitterCore<CoreOnly>)) -> Vec<String> {
    let mut core = EmitterCore::<CoreOnly>::new(Unreached, None, "the issue tracker");
    run(&mut core);
    let buffer = std::mem::take(&mut core.output().buffer);
    settle_pending(buffer, &core.cgp_spans, |header| {
        core.dedup.records_header(header)
    })
    .iter()
    .map(BufEntry::diag)
    .map(|diag| diag.messages[0].0.as_str().unwrap_or_default().to_owned())
    .collect()
}

// Property: a `?`-operator error on an expression whose failure a stage reshaped is dropped,
//   whichever of the two is finished first.
#[test]
fn a_reshaped_error_drops_its_cascade() {
    source::with_source(SOURCE, |_, span| {
        for cascade_first in [true, false] {
            let messages = printed(|core| {
                if cascade_first {
                    finish(core, CASCADE, span(TRY), false);
                }
                core.finish_reshaped(error(FAILURE, span(CALL)));
                if !cascade_first {
                    finish(core, CASCADE, span(TRY), false);
                }
            });
            assert_eq!(messages, [FAILURE], "cascade first: {cascade_first}");
        }
    });
}

// Property: a rewritten failure that repeats one already shown is dropped, and still drops the
//   `?`-operator error on its own expression.
#[test]
fn a_repeated_failure_still_drops_its_cascade() {
    source::with_source(SOURCE, |_, span| {
        let messages = printed(|core| {
            finish(core, FAILURE, span(CALL), true);
            finish(core, FAILURE, span(OTHER_CALL), true);
            finish(core, CASCADE, span(OTHER_TRY), false);
        });
        assert_eq!(messages, [FAILURE]);
    });
}

// Property: an error that the tool left as rustc wrote it drops no `?`-operator error.
#[test]
fn an_untouched_error_keeps_the_question_mark_error() {
    source::with_source(SOURCE, |_, span| {
        let messages = printed(|core| {
            finish(core, FAILURE, span(CALL), false);
            finish(core, CASCADE, span(TRY), false);
        });
        assert_eq!(messages, [FAILURE, CASCADE]);
    });
}

// Concern: a `?`-operator error that the text rewrite reworded could record its own span, and so
//   count as the failure that drops it.
// Handled: `finish` records no span for a `?`-operator error.
#[test]
fn a_reworded_question_mark_error_does_not_drop_itself() {
    source::with_source(SOURCE, |_, span| {
        let messages = printed(|core| finish(core, CASCADE, span(TRY), true));
        assert_eq!(messages, [CASCADE]);
    });
}

// Property: a declined failure is dropped when a resolved one of its class came first, although the
//   resolved one shows its cause in place of the class's headline.
#[test]
fn a_resolved_failure_drops_a_declined_one_of_its_class() {
    source::with_source(SOURCE, |_, span| {
        let class_header = "[CGP-E001] `App` cannot implement `CanGreet`";
        let messages = printed(|core| {
            let resolved = error("[CGP-E101] missing field `name`", span(CALL));
            let headers = [class_header.to_owned()];
            assert!(!core.is_repeat_report(&resolved, Some("the cause"), &headers));
            finish(core, class_header, span(OTHER_CALL), true);
        });
        assert!(messages.is_empty(), "{messages:?}");
    });
}

// Property: a declined failure waits for the flush, to be dropped if a resolved one recorded its
//   headline, exactly when the text rewrite reworded it and its headline carries a class's code.
#[test]
fn only_a_reworded_class_headline_waits_for_the_flush() {
    const CLASS: &str = "[CGP-E002] the provider trait `Greeter` is not implemented";
    const ROOT_CAUSE: &str = "[CGP-E110] missing field `name` on `App`";
    source::with_source(SOURCE, |_, span| {
        for (message, rewritten, waits) in [
            (CLASS, true, true),
            (CLASS, false, false),
            (ROOT_CAUSE, true, false),
            (FAILURE, true, false),
        ] {
            let mut core = EmitterCore::<CoreOnly>::new(Unreached, None, "the issue tracker");
            finish(&mut core, message, span(CALL), rewritten);
            let buffer = std::mem::take(&mut core.output().buffer);
            let [entry] = buffer.as_slice() else {
                panic!("one diagnostic is buffered for {message:?}");
            };
            assert_eq!(
                matches!(entry, BufEntry::Pending(_)),
                waits,
                "{message:?}, rewritten: {rewritten}"
            );
        }
    });
}
