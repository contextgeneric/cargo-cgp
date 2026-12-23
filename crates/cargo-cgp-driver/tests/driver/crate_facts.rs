//! Tests for the facts about the crate, and for the edits of a diagnostic that depend on them, over
//! a context that answers in the compiler's place.
//!
//! The fixtures under `tests/ui/pass-through/` pin the compiler's own answers for a crate without
//! CGP.

use std::cell::{Cell, RefCell};
use std::sync::Arc;

use cargo_cgp_driver::emitter::{
    CanDropMacroSuggestions, CanPostprocess, CrateFactReader, CrateFactReaderComponent, CrateFacts,
    KnowsCrateFacts,
};
use cargo_cgp_driver::emitter_context::BuildMessageCx;
use cargo_cgp_postprocess::MessageCxBuilderComponent;
use cargo_cgp_strip_paths::AmbiguousNames;
use cargo_cgp_text_pass::Origin;
use cgp::prelude::*;
use rustc_errors::{
    Applicability, CodeSuggestion, DiagInner, DiagMessage, Level, Substitution, SubstitutionPart,
    SuggestionStyle, Suggestions,
};
use rustc_span::source_map::{FilePathMapping, SourceMap};
use rustc_span::{BytePos, FileName, Span, create_default_session_globals_then};

/// A question to the compiler.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Asked {
    UsesCgp,
    AmbiguousNames { read_glob_items: bool },
}

/// A context that answers for a crate that uses CGP, for one that does not, or not yet, and records
/// each question.
#[derive(HasField)]
struct TestEmitter {
    emitter_core: TestCore,
    cgp_used: Cell<Option<bool>>,
    asked: RefCell<Vec<Asked>>,
}

/// The parts of the emitter's core that the edits read.
#[derive(HasField)]
struct TestCore {
    facts: CrateFacts,
    source_map: Option<Arc<SourceMap>>,
}

/// Answers from the context's field.
struct AnswerFromField;

#[cgp_impl(AnswerFromField)]
impl CrateFactReader for TestEmitter {
    fn read_uses_cgp(&self) -> Option<bool> {
        self.asked.borrow_mut().push(Asked::UsesCgp);
        self.cgp_used.get()
    }

    fn read_ambiguous_names(&self, read_glob_items: bool) -> Option<AmbiguousNames> {
        self.asked
            .borrow_mut()
            .push(Asked::AmbiguousNames { read_glob_items });
        self.cgp_used.get().map(|_| AmbiguousNames::default())
    }
}

delegate_components! {
    TestEmitter {
        CrateFactReaderComponent: AnswerFromField,
        MessageCxBuilderComponent: BuildMessageCx,
    }
}

impl TestEmitter {
    /// The context whose compiler answers `cgp_used`, over `source_map`.
    fn new(cgp_used: Option<bool>, source_map: Option<Arc<SourceMap>>) -> Self {
        Self {
            emitter_core: TestCore {
                facts: CrateFacts::default(),
                source_map,
            },
            cgp_used: Cell::new(cgp_used),
            asked: RefCell::default(),
        }
    }
}

/// An encoding that the post-processing resugars, as rustc prints it.
const ENCODED: &str = "Symbol<2, Chars<'i', Chars<'d', Nil>>>";

/// A diagnostic that every edit would change: its message holds [`ENCODED`], and its one suggestion
/// inserts a name that a macro generated.
fn diagnostic(insert_at: Span) -> DiagInner {
    let mut diag = DiagInner::new(Level::Error, format!("expected `{ENCODED}`"));
    diag.suggestions = Suggestions::Enabled(vec![CodeSuggestion {
        substitutions: vec![Substitution {
            parts: vec![SubstitutionPart {
                span: insert_at,
                snippet: ": __Context__".to_owned(),
            }],
        }],
        msg: DiagMessage::from("consider restricting the type parameter"),
        style: SuggestionStyle::ShowCode,
        applicability: Applicability::MaybeIncorrect,
    }]);
    diag
}

/// `diagnostic` after both edits on a context whose compiler answers `cgp_used`, beside the
/// diagnostic as it was.
#[expect(
    clippy::arc_with_non_send_sync,
    reason = "rustc's session shares its source map in an `Arc`"
)]
fn edited(cgp_used: Option<bool>, origin: Origin) -> (DiagInner, DiagInner) {
    create_default_session_globals_then(|| {
        let map = SourceMap::new(FilePathMapping::empty());
        let file = map.new_source_file(
            FileName::Custom("main.rs".to_owned()),
            "fn area<T>() {}".to_owned(),
        );
        let caret = file.start_pos + BytePos(9);
        let before = diagnostic(Span::with_root_ctxt(caret, caret));
        let emitter = TestEmitter::new(cgp_used, Some(Arc::new(map)));
        let mut diag = before.clone();
        emitter.postprocess(&mut diag, origin);
        emitter.drop_macro_suggestions(&mut diag);
        (before, diag)
    })
}

/// The main message of `diag`, and how many suggestions it has.
fn shown(diag: &DiagInner) -> (String, usize) {
    let DiagMessage::Str(message) = &diag.messages[0].0 else {
        panic!("the message is a plain string");
    };
    let Suggestions::Enabled(suggestions) = &diag.suggestions else {
        panic!("the suggestions stay enabled");
    };
    (message.to_string(), suggestions.len())
}

// Property: for every diagnostic that the tool did not rewrite, the edits leave it exactly as rustc
//   built it when the crate does not use CGP, and when the compiler cannot say yet.
#[test]
fn a_diagnostic_of_a_crate_without_cgp_passes_through() {
    for cgp_used in [Some(false), None] {
        let (before, after) = edited(cgp_used, Origin::Untransformed);
        // `DiagInner` has no equality, and its `Debug` form holds every field.
        assert_eq!(format!("{before:?}"), format!("{after:?}"), "{cgp_used:?}");
    }
}

// Property: in a crate that uses CGP, the same diagnostic is resugared and loses the suggestion, so
//   the test above compares a diagnostic that the edits would change.
#[test]
fn a_diagnostic_of_a_crate_with_cgp_is_edited() {
    let (_, after) = edited(Some(true), Origin::Untransformed);
    assert_eq!(shown(&after), ("expected `Symbol!(\"id\")`".to_owned(), 0));
}

// Property: a diagnostic that the tool rewrote is post-processed whatever the crate uses, and only
//   the drop of a suggestion still depends on it.
#[test]
fn a_rewritten_diagnostic_is_always_postprocessed() {
    for cgp_used in [Some(false), None] {
        let (_, after) = edited(cgp_used, Origin::Rewritten);
        assert_eq!(
            shown(&after),
            ("expected `Symbol!(\"id\")`".to_owned(), 1),
            "{cgp_used:?}"
        );
    }
}

// Property: a fact is asked again while the compiler cannot answer, and the first answer is kept.
#[test]
fn a_fact_is_asked_until_it_is_answered() {
    let emitter = TestEmitter::new(None, None);
    assert!(
        !emitter.uses_cgp(),
        "no answer reads as a crate without CGP"
    );
    emitter.ambiguous_names(Origin::Rewritten);
    emitter.cgp_used.set(Some(true));
    for _ in 0..2 {
        assert!(emitter.uses_cgp());
        emitter.ambiguous_names(Origin::Rewritten);
    }
    let names = Asked::AmbiguousNames {
        read_glob_items: true,
    };
    assert_eq!(
        *emitter.asked.borrow(),
        [Asked::UsesCgp, names, Asked::UsesCgp, names]
    );
}

// Property: only a rewritten diagnostic, which arrives after lowering, has the globs' items read,
//   and the answers for the two origins are kept apart.
#[test]
fn only_a_rewritten_diagnostic_reads_the_glob_items() {
    let emitter = TestEmitter::new(Some(true), None);
    for origin in [Origin::Untransformed, Origin::Rewritten] {
        emitter.ambiguous_names(origin);
        emitter.ambiguous_names(origin);
    }
    assert_eq!(
        *emitter.asked.borrow(),
        [false, true].map(|read_glob_items| Asked::AmbiguousNames { read_glob_items })
    );
}

// Property: the post-processing asks for the names that the diagnostic's origin allows. One that
//   the tool left alone can arrive before the HIR exists, so it never has the globs' items read.
#[test]
fn the_postprocessing_asks_for_the_names_of_its_origin() {
    for (origin, read_glob_items) in [(Origin::Untransformed, false), (Origin::Rewritten, true)] {
        let emitter = TestEmitter::new(Some(true), None);
        let mut diag = DiagInner::new(Level::Error, "a message");
        emitter.postprocess(&mut diag, origin);
        let asked = emitter.asked.borrow();
        let names: Vec<_> = asked
            .iter()
            .filter(|&&asked| asked != Asked::UsesCgp)
            .collect();
        assert_eq!(
            names,
            [&Asked::AmbiguousNames { read_glob_items }],
            "{origin:?}"
        );
    }
}
