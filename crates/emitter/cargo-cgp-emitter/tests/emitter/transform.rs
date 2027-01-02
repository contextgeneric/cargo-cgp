//! Tests for what the transform and the flush do with a diagnostic
//! ([`cargo_cgp_emitter::CanTransform`], [`cargo_cgp_emitter::CanFlush`]), and for
//! what the emitter that the session holds does with one still queued and with every other call
//! ([`cargo_cgp_emitter::DeferringEmitter`]), over a context whose one stage reads its
//! decision off the message. The last test runs a pass over the buffer
//! ([`cargo_cgp_emitter::buffer_pass`]).
//!
//! The fixtures under `tests/ui/` pin the same steps with every stage and the compiler. These tests
//! cover what no fixture shows
//! (`cgp-knowledge-base/cargo-cgp/implementation/emitter/README.md`).

use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use cargo_cgp_buffer::BufEntry;
use cargo_cgp_cause::LeafTypeProviderComponent;
use cargo_cgp_claim::Claim;
use cargo_cgp_emitter::{
    CanFlush, CanTransform, CheckEntryPreferrer, CheckEntryPreferrerComponent, CrateFactReader,
    CrateFactReaderComponent, DeferringEmitter, DiagnosticResolver, DiagnosticResolverComponent,
    EmitterCore, InnerEmitterTypeProviderComponent, Resolution, buffer_pass, defer,
};
use cargo_cgp_facts::{HasSpanType, SpanTypeProviderComponent};
use cargo_cgp_leaf::Leaf;
use cargo_cgp_plan::{ClassPlan, SpanPolicy};
use cargo_cgp_postprocess::MessageCxBuilderComponent;
use cargo_cgp_rustc_testing::with_source;
use cargo_cgp_stage::{
    DiagnosticTypeProviderComponent, HasDiagnosticType, HasReshapeType, Stage, StageComponent,
};
use cargo_cgp_strip_paths::AmbiguousNames;
use cargo_cgp_wording_wiring::SharedWordings;
use cgp::prelude::*;
use rustc_data_structures::sync::set_dyn_thread_safe_mode;
use rustc_errors::emitter::{Emitter, TimingEvent};
use rustc_errors::timings::{TimingRecord, TimingSection};
use rustc_errors::{DiagInner, Level, MultiSpan};
use rustc_span::Span;
use rustc_span::source_map::SourceMap;

use crate::emitter::support::BuildMessageCx;

/// The calls `make()` and `take()` are bytes 8 to 14 and 24 to 30, each followed by its `?`.
const SOURCE: &str = "let _ = make()?;let _ = take()?;";
const CALL: (u32, u32) = (8, 14);
const TRY: (u32, u32) = (8, 15);
const OTHER_CALL: (u32, u32) = (24, 30);

/// The message that the stage claims, and the header that it writes.
const MISTAKE: &str = "a mistake";
const RESHAPED: &str = "[CGP-E011] the mistake, reworded";
/// The message that the resolver's step drops.
const CONSEQUENCE: &str = "a consequence of another mistake";
/// The message that the stage panics on.
const BUG: &str = "a bug in the stage";
/// rustc's `?`-operator error.
const CASCADE: &str = "the `?` operator can only be applied to values that implement `Try`";

/// A context whose inner emitter records what it is given.
#[derive(HasField)]
struct TestEmitter {
    emitter_core: EmitterCore<TestEmitter>,
}

impl Drop for TestEmitter {
    fn drop(&mut self) {
        self.flush_diagnostics();
    }
}

/// Records the main message of each diagnostic, the first line of each note, and each other call.
/// Its answers are not those of [`Emitter`]'s default methods.
struct Recorder(Arc<Mutex<Vec<String>>>);

impl Recorder {
    fn record(&self, call: String) {
        let mut seen = self.0.lock().expect("no test panics while it records");
        seen.push(call);
    }
}

impl Emitter for Recorder {
    fn emit_diagnostic(&mut self, diag: DiagInner) {
        let text = |message: &rustc_errors::DiagMessage| {
            let text = message.as_str().unwrap_or_default();
            text.lines().next().unwrap_or_default().to_owned()
        };
        let mut seen = self.0.lock().expect("no test panics while it records");
        seen.push(text(&diag.messages[0].0));
        seen.extend(diag.children.iter().map(|child| text(&child.messages[0].0)));
    }

    fn emit_artifact_notification(&mut self, path: &Path, artifact_type: &str) {
        self.record(format!("artifact {} {artifact_type}", path.display()));
    }

    fn emit_timing_section(&mut self, record: TimingRecord, event: TimingEvent) {
        let event = match event {
            TimingEvent::Start => "start",
            TimingEvent::End => "end",
        };
        self.record(format!("timing {:?} {event}", record.section));
    }

    fn emit_future_breakage_report(&mut self, diags: Vec<DiagInner>) {
        self.record(format!("future breakage {}", diags.len()));
    }

    fn emit_unused_externs(&mut self, level: rustc_lint_defs::Level, unused_externs: &[&str]) {
        self.record(format!("unused externs {level:?} {unused_externs:?}"));
    }

    fn should_show_explain(&self) -> bool {
        false
    }

    fn supports_color(&self) -> bool {
        true
    }

    fn source_map(&self) -> Option<&SourceMap> {
        None
    }
}

/// Claims [`MISTAKE`], and panics on [`BUG`].
#[cgp_impl(new DecideByMessage)]
#[use_type(HasDiagnosticType.{Diagnostic = DiagInner}, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle> {
    fn run_stage(&mut self, _handle: Option<Handle>, diag: &DiagInner) -> Option<Claim<Reshape>> {
        let message = diag.messages[0].0.as_str();
        assert_ne!(message, Some(BUG), "the stage has a bug");
        (message == Some(MISTAKE)).then(|| {
            let plan = ClassPlan {
                header: RESHAPED.to_owned(),
                notes: Vec::new(),
            };
            Claim::Take(Self::new_reshape(plan, Vec::new(), SpanPolicy::Keep))
        })
    }
}

/// Drops [`CONSEQUENCE`], and declines every other diagnostic, which it leaves as it is.
#[cgp_impl(new DeclineOthers)]
#[use_type(HasDiagnosticType.{Diagnostic = DiagInner})]
impl<Handle> DiagnosticResolver<Handle> {
    fn resolve_diagnostic(&self, _handle: Option<Handle>, diag: &mut DiagInner) -> Resolution {
        if diag.messages[0].0.as_str() == Some(CONSEQUENCE) {
            Resolution::Drop
        } else {
            Resolution::Declined { rewritten: false }
        }
    }
}

/// Answers for a crate that does not use CGP.
#[cgp_impl(new WithoutCgp)]
impl CrateFactReader {
    fn read_uses_cgp(&self) -> Option<bool> {
        Some(false)
    }

    fn read_ambiguous_names(&self, _read_glob_items: bool) -> Option<AmbiguousNames> {
        None
    }
}

/// Finds no check entry.
#[cgp_impl(new WithoutCheckEntries)]
#[use_type(HasSpanType.Span)]
impl<Handle> CheckEntryPreferrer<Handle> {
    fn is_check_entry(_handle: Handle, _span: Span) -> bool {
        false
    }
}

delegate_components! {
    TestEmitter {
        namespace DefaultNamespace;

        @cargo_cgp.facts.types.SpanTypeProviderComponent: UseType<Span>,
        @cargo_cgp.wording: SharedWordings,
        CheckEntryPreferrerComponent: WithoutCheckEntries,
        InnerEmitterTypeProviderComponent: UseType<Recorder>,
        DiagnosticTypeProviderComponent: UseType<DiagInner>,
        CrateFactReaderComponent: WithoutCgp,
        MessageCxBuilderComponent: BuildMessageCx,
        DiagnosticResolverComponent: DeclineOthers,
        StageComponent: DecideByMessage,
        LeafTypeProviderComponent: UseType<Leaf>,
    }
}

/// A context whose inner emitter records into `seen`.
fn recording_into(seen: &Arc<Mutex<Vec<String>>>) -> TestEmitter {
    TestEmitter {
        emitter_core: EmitterCore::<TestEmitter>::new(Recorder(seen.clone()), None, "the tracker"),
    }
}

/// Held while a test wraps a context in a session's emitter. The queue of the analysis belongs to
/// the process, so such an emitter also takes what another test queued.
static ONE_SESSION: Mutex<()> = Mutex::new(());

/// Wait for the other tests that hold a session's emitter, and set the thread mode of rustc that
/// wrapping a context needs.
fn start_session() -> MutexGuard<'static, ()> {
    set_dyn_thread_safe_mode(true);
    ONE_SESSION.lock().unwrap_or_else(PoisonError::into_inner)
}

/// An error of `message` at `caret`.
fn error(message: &str, caret: Span) -> DiagInner {
    let mut diag = DiagInner::new(Level::Error, message.to_owned());
    diag.span = MultiSpan::from_span(caret);
    diag
}

/// What the inner emitter is given once a context that transformed `diagnostics` is dropped.
fn emitted(diagnostics: &[(&str, (u32, u32))]) -> Vec<String> {
    let seen = Arc::new(Mutex::new(Vec::new()));
    with_source(SOURCE, |_, span| {
        let mut emitter = recording_into(&seen);
        for &(message, caret) in diagnostics {
            emitter.emit_now(error(message, span(caret)));
        }
        let before = seen.lock().expect("nothing panicked").len();
        assert_eq!(before, 0, "nothing is emitted before the flush");
    });
    let seen = seen.lock().expect("nothing panicked");
    seen.clone()
}

// Property: a `?`-operator error on an expression whose failure a stage reshaped is dropped,
//   whichever of the two arrives first, and one on another expression is kept.
// Relies on: the core's `finish_reshaped` records the spans, by the tests in `emitter_core.rs`.
#[test]
fn a_reshape_records_its_spans_for_the_cascade() {
    assert_eq!(emitted(&[(MISTAKE, CALL), (CASCADE, TRY)]), [RESHAPED]);
    assert_eq!(emitted(&[(CASCADE, TRY), (MISTAKE, CALL)]), [RESHAPED]);
    assert_eq!(
        emitted(&[(MISTAKE, OTHER_CALL), (CASCADE, TRY)]),
        [RESHAPED, CASCADE]
    );
}

// Concern: the flush merges what rustc repeats only in a crate that uses CGP. When the resolver's
//   step drops every diagnostic that could decide this fact, a repeat from name resolution stays.
// Handled: the tail decides the fact for a dropped diagnostic too.
// Property: a diagnostic that no stage claims decides whether the crate uses CGP, whether the
//   resolver's step drops it or not.
#[test]
fn a_dropped_diagnostic_decides_the_facts_of_the_crate() {
    for message in [CONSEQUENCE, CASCADE] {
        with_source(SOURCE, |_, span| {
            let mut emitter = recording_into(&Arc::default());
            assert_eq!(emitter.emitter_core.facts.cgp_used.get(), None);
            emitter.emit_now(error(message, span(CALL)));
            let decided = emitter.emitter_core.facts.cgp_used.get();
            assert_eq!(decided, Some(&false), "{message}");
        });
    }
}

// Property: a panic in a stage costs no diagnostic: the one it interrupts is emitted as rustc built
//   it with a note on the panic, and the next one is transformed.
#[test]
fn a_panic_in_a_stage_keeps_the_diagnostic() {
    let seen = emitted(&[(BUG, CALL), (MISTAKE, OTHER_CALL)]);
    let [bug, note, reshaped] = &seen[..] else {
        panic!("two diagnostics and one note, not {seen:?}");
    };
    assert_eq!([bug, reshaped], [BUG, RESHAPED]);
    assert!(note.contains("the stage has a bug"), "{note}");
}

// Concern: a fatal error in the passes after type checking ends the compilation while the queue of
//   the analysis still holds diagnostics, which would then never be shown.
// Handled: the session's emitter buffers them as rustc built them when it is dropped.
// Property: a diagnostic still queued then is emitted as it stands, after the one that was
//   transformed as it arrived.
#[test]
fn a_diagnostic_still_queued_is_emitted_when_the_session_ends() {
    let _session = start_session();
    let seen = Arc::new(Mutex::new(Vec::new()));
    with_source(SOURCE, |_, span| {
        let mut session = DeferringEmitter::new(recording_into(&seen));
        session.emit_diagnostic(error(MISTAKE, span(CALL)));
        defer(error(MISTAKE, span(OTHER_CALL)));
    });
    let seen = seen.lock().expect("nothing panicked");
    assert_eq!(*seen, [RESHAPED, MISTAKE]);
}

// Concern: `Emitter` has a default body for each of these calls, so an emitter that wraps another
//   and leaves one out still compiles, and the call is lost.
// Handled: the session's emitter passes each to the compiler's own.
// Property: each call other than a diagnostic reaches the inner emitter as it is made, with its
//   arguments, and each question gets the inner emitter's answer.
#[test]
fn every_other_call_reaches_the_inner_emitter_at_once() {
    let _session = start_session();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let mut session = DeferringEmitter::new(recording_into(&seen));

    session.emit_artifact_notification(Path::new("lib.rmeta"), "metadata");
    let record = TimingRecord {
        section: TimingSection::Linking,
        timestamp: 0,
    };
    session.emit_timing_section(record, TimingEvent::End);
    session.emit_future_breakage_report(vec![DiagInner::new(Level::Warning(None), "a lint")]);
    session.emit_unused_externs(rustc_lint_defs::Level::Warn, &["serde"]);

    assert_eq!(
        *seen.lock().expect("nothing panicked"),
        [
            "artifact lib.rmeta metadata",
            "timing Linking end",
            "future breakage 1",
            "unused externs Warn [\"serde\"]",
        ]
    );
    assert!(!session.should_show_explain());
    assert!(session.supports_color());
}

// Concern: a query that a pass runs can report a diagnostic, which waits for the lock on the
//   buffer, and moves the entries that the pass is about to edit.
// Handled: the pass runs its search with the lock released, and edits only when the entries that it
//   collected are still the same.
// Property: a pass edits the buffer after its search, and leaves it alone when the search panics or
//   when the buffer has changed by then.
#[test]
fn a_pass_edits_only_the_entries_that_it_searched() {
    let _session = start_session();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let mut session = DeferringEmitter::new(recording_into(&seen));
    let late = |message: &str| DiagInner::new(Level::Error, message.to_owned());
    session.emit_diagnostic(late("first"));
    let positions = |buffer: &[BufEntry]| (0..buffer.len()).collect::<Vec<_>>();

    buffer_pass(
        positions,
        |_| session.emit_diagnostic(late("second")),
        |buffer, _, ()| buffer.clear(),
    );
    buffer_pass(
        positions,
        |_| -> () { panic!("a bug in the pass") },
        |buffer, _, ()| buffer.clear(),
    );
    buffer_pass(
        positions,
        |found| found.len(),
        |buffer, _, found| {
            assert_eq!(found, 2);
            buffer.remove(0);
        },
    );
    drop(session);
    assert_eq!(*seen.lock().expect("nothing panicked"), ["second"]);
}
