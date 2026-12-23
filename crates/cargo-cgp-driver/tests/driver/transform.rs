//! Tests for what the transform and the flush do with a diagnostic
//! ([`cargo_cgp_driver::emitter::CanTransform`], [`cargo_cgp_driver::emitter::CanFlush`]), and for
//! what the emitter that the session holds does with one still queued
//! ([`cargo_cgp_driver::emitter::DeferringEmitter`]), over a context whose one stage reads its
//! decision off the message.
//!
//! The fixtures under `tests/ui/` pin the same steps with every stage and the compiler. These tests
//! cover what no fixture shows
//! (`cgp-knowledge-base/cargo-cgp/implementation/emitter/README.md`).

use std::sync::{Arc, Mutex};

use cargo_cgp_driver::emitter::{
    CanFlush, CanTransform, CheckEntryPreferrer, CheckEntryPreferrerComponent, CrateFactReader,
    CrateFactReaderComponent, DeferringEmitter, DiagnosticResolver, DiagnosticResolverComponent,
    DiagnosticTypeProviderComponent, EmitterCore, HasDiagnosticType, HasReshapeType, HasSpanType,
    InnerEmitterTypeProviderComponent, Resolution, SpanTypeProviderComponent, Stage,
    StageComponent, defer,
};
use cargo_cgp_error_processing::{AmbiguousNames, Claim, ClassPlan, SpanPolicy};
use cgp::prelude::*;
use rustc_data_structures::sync::set_dyn_thread_safe_mode;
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

/// The message that the stage claims, and the header that it writes.
const MISTAKE: &str = "a mistake";
const RESHAPED: &str = "[CGP-E011] the mistake, reworded";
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

/// Records the main message of each diagnostic, and the first line of each note.
struct Recorder(Arc<Mutex<Vec<String>>>);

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
                helps: Vec::new(),
            };
            Claim::Take(Self::new_reshape(plan, SpanPolicy::Keep))
        })
    }
}

/// Declines every diagnostic, and leaves it as it is.
#[cgp_impl(new DeclineEvery)]
#[use_type(HasDiagnosticType.Diagnostic)]
impl<Handle> DiagnosticResolver<Handle> {
    fn resolve_diagnostic(&self, _handle: Option<Handle>, _diag: &mut Diagnostic) -> Resolution {
        Resolution::Declined { rewritten: false }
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
        CheckEntryPreferrerComponent: WithoutCheckEntries,
        InnerEmitterTypeProviderComponent: UseType<Recorder>,
        DiagnosticTypeProviderComponent: UseType<DiagInner>,
        SpanTypeProviderComponent: UseType<Span>,
        CrateFactReaderComponent: WithoutCgp,
        DiagnosticResolverComponent: DeclineEvery,
        StageComponent: DecideByMessage,
    }
}

/// A context whose inner emitter records into `seen`.
fn recording_into(seen: &Arc<Mutex<Vec<String>>>) -> TestEmitter {
    TestEmitter {
        emitter_core: EmitterCore::<TestEmitter>::new(Recorder(seen.clone()), None, "the tracker"),
    }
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
    source::with_source(SOURCE, |_, span| {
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
// Relies on: the core's `finish_reshaped` records the spans, by `tests/driver/emitter_core.rs`.
#[test]
fn a_reshape_records_its_spans_for_the_cascade() {
    assert_eq!(emitted(&[(MISTAKE, CALL), (CASCADE, TRY)]), [RESHAPED]);
    assert_eq!(emitted(&[(CASCADE, TRY), (MISTAKE, CALL)]), [RESHAPED]);
    assert_eq!(
        emitted(&[(MISTAKE, OTHER_CALL), (CASCADE, TRY)]),
        [RESHAPED, CASCADE]
    );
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
    // The registrations that wrapping a context makes need rustc's thread mode.
    set_dyn_thread_safe_mode(true);
    let seen = Arc::new(Mutex::new(Vec::new()));
    source::with_source(SOURCE, |_, span| {
        let mut session = DeferringEmitter::new(recording_into(&seen));
        session.emit_diagnostic(error(MISTAKE, span(CALL)));
        defer(error(MISTAKE, span(OTHER_CALL)));
    });
    let seen = seen.lock().expect("nothing panicked");
    assert_eq!(*seen, [RESHAPED, MISTAKE]);
}
