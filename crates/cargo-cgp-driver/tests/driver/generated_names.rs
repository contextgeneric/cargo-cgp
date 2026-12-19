//! Tests for the pass that writes an `E0106` suggestion's generated lifetime as `'_` and drops
//! the suggestions that name another generated identifier.
//!
//! Each test builds rustc's diagnostic by hand over one in-memory source file, where the
//! suggestion inserts a lifetime before `str` in `Cow<str>`.

use cargo_cgp_driver::emitter::drop_generated_names;
use cargo_cgp_error_processing::ELIDED_LIFETIME_HELP;
use rustc_errors::codes::{E0106, E0277};
use rustc_errors::{
    Applicability, CodeSuggestion, DiagInner, DiagMessage, ErrCode, Level, Substitution,
    SubstitutionPart, SuggestionStyle, Suggestions,
};
use rustc_span::Span;

use crate::driver::source::with_source;

/// The method whose return type hides its lifetime; `INSERT` is the empty range before `str`.
const SOURCE: &str = "fn name(&self) -> Cow<str>;\n";
const INSERT: (u32, u32) = (22, 22);

/// rustc's message on the suggestion, before the pass.
const RUSTC_MESSAGE: &str = "consider using one of the available lifetimes here";

/// A diagnostic with `code` and one suggestion that offers each of `snippets` at `at`.
fn suggesting(code: ErrCode, at: Span, snippets: &[&str]) -> DiagInner {
    let mut diag = DiagInner::new(Level::Error, "missing lifetime specifier");
    diag.code = Some(code);
    diag.suggestions = Suggestions::Enabled(vec![CodeSuggestion {
        substitutions: snippets
            .iter()
            .map(|snippet| Substitution {
                parts: vec![SubstitutionPart {
                    span: at,
                    snippet: (*snippet).to_owned(),
                }],
            })
            .collect(),
        msg: DiagMessage::from(RUSTC_MESSAGE),
        style: SuggestionStyle::ShowCode,
        applicability: Applicability::MachineApplicable,
    }]);
    diag
}

/// The one suggestion left on `diag`, as its message and the snippet of each substitution.
fn suggestion(diag: &DiagInner) -> Option<(String, Vec<String>, Applicability)> {
    let Suggestions::Enabled(suggestions) = &diag.suggestions else {
        return None;
    };
    let [suggestion] = suggestions.as_slice() else {
        return None;
    };
    let DiagMessage::Str(msg) = &suggestion.msg else {
        return None;
    };
    let snippets = suggestion
        .substitutions
        .iter()
        .map(|substitution| substitution.parts[0].snippet.clone())
        .collect();
    Some((msg.to_string(), snippets, suggestion.applicability))
}

// Property: the postcondition of `elide_generated_lifetime_suggestions`, through
// `drop_generated_names`: an `E0106` suggestion whose every substitution inserts a generated
// lifetime takes `ELIDED_LIFETIME_HELP` and `'_`, as `MaybeIncorrect`.
#[test]
fn a_generated_lifetime_alone_becomes_the_elided_lifetime() {
    with_source(SOURCE, |source_map, span| {
        let mut diag = suggesting(E0106, span(INSERT), &["'__a__, "]);
        drop_generated_names(&mut diag, source_map);
        assert_eq!(
            suggestion(&diag),
            Some((
                ELIDED_LIFETIME_HELP.to_owned(),
                vec!["'_, ".to_owned()],
                Applicability::MaybeIncorrect
            )),
            "the suggestion writes `Cow<'_, str>`"
        );
    });
}

// Concern: a suggestion that offers a generated lifetime beside a lifetime the program declares
// would read "write the lifetime as `'_`" over both alternatives.
// Handled: only a suggestion whose every substitution was elided takes the new wording; this one
// keeps rustc's, which names no single lifetime.
#[test]
fn a_generated_lifetime_beside_another_keeps_rustcs_wording() {
    with_source(SOURCE, |source_map, span| {
        let mut diag = suggesting(E0106, span(INSERT), &["'__a__, ", "'a, "]);
        drop_generated_names(&mut diag, source_map);
        assert_eq!(
            suggestion(&diag),
            Some((
                RUSTC_MESSAGE.to_owned(),
                vec!["'_, ".to_owned(), "'a, ".to_owned()],
                Applicability::MaybeIncorrect
            )),
            "both alternatives stay, the generated one elided"
        );
    });
}

// Concern: two generated lifetimes offered as alternatives would both become `'_`, so the help
// would repeat one fix.
// Handled: substitutions that the elision makes equal are kept once.
#[test]
fn two_generated_lifetimes_give_one_elided_alternative() {
    with_source(SOURCE, |source_map, span| {
        let mut diag = suggesting(E0106, span(INSERT), &["'__a__, ", "'__b__, "]);
        drop_generated_names(&mut diag, source_map);
        assert_eq!(
            suggestion(&diag),
            Some((
                ELIDED_LIFETIME_HELP.to_owned(),
                vec!["'_, ".to_owned()],
                Applicability::MaybeIncorrect
            )),
            "the two alternatives become one"
        );
    });
}

// Property: outside an `E0106`, a suggestion that inserts a generated lifetime is dropped, not
// elided, since only a missing lifetime has the signature's elision to name.
#[test]
fn a_generated_lifetime_outside_e0106_is_dropped() {
    with_source(SOURCE, |source_map, span| {
        let mut diag = suggesting(E0277, span(INSERT), &["'__a__, "]);
        drop_generated_names(&mut diag, source_map);
        let Suggestions::Enabled(suggestions) = &diag.suggestions else {
            panic!("the suggestions stay enabled");
        };
        assert!(suggestions.is_empty(), "the suggestion goes");
    });
}
