//! Tests for the suggestions that an edit keeps.

use cargo_cgp_rustc_diag::{drop_associated_syntax_advice, retain_substitutions, subdiag};
use rustc_errors::{
    Applicability, CodeSuggestion, DiagInner, Level, MultiSpan, Sublevel, Substitution,
    SubstitutionPart, SuggestionStyle, Suggestions,
};
use rustc_span::{BytePos, DUMMY_SP, Span};

/// A suggestion that offers each of `snippets` as an alternative.
fn suggestion(snippets: &[&str]) -> CodeSuggestion {
    let alternatives = snippets.iter().map(|snippet| Substitution {
        parts: vec![SubstitutionPart {
            span: DUMMY_SP,
            snippet: (*snippet).to_owned(),
        }],
    });
    CodeSuggestion {
        substitutions: alternatives.collect(),
        msg: "consider restricting the type parameter".into(),
        style: SuggestionStyle::ShowAlways,
        applicability: Applicability::MaybeIncorrect,
    }
}

/// The snippets of each suggestion of `diag`, and whether its suggestions are sealed.
fn shown(diag: &DiagInner) -> (Vec<Vec<&str>>, bool) {
    let (suggestions, sealed): (&[CodeSuggestion], _) = match &diag.suggestions {
        Suggestions::Enabled(suggestions) => (suggestions, false),
        Suggestions::Sealed(suggestions) => (suggestions, true),
        Suggestions::Disabled => (&[], false),
    };
    let snippets = suggestions.iter().map(|suggestion| {
        let alternatives = suggestion.substitutions.iter();
        alternatives
            .map(|one| one.parts[0].snippet.as_str())
            .collect()
    });
    (snippets.collect(), sealed)
}

// Property: a wrong alternative goes without the right ones beside it, a suggestion that is left
//   with none goes whole, and sealed suggestions stay sealed.
#[test]
fn a_suggestion_goes_with_its_last_alternative() {
    let both = || vec![suggestion(&["wrong", "right"]), suggestion(&["wrong"])];
    let states = [
        (Suggestions::Enabled(both()), false),
        (Suggestions::Sealed(both().into_boxed_slice()), true),
    ];
    for (suggestions, sealed) in states {
        let mut diag = DiagInner::new(Level::Error, "a bound");
        diag.suggestions = suggestions;
        retain_substitutions(&mut diag, |one| one.parts[0].snippet == "right");
        assert_eq!(shown(&diag), (vec![vec!["right"]], sealed));
    }
}

// Property: the suggestion to call through the type of the value goes when the answer on the trait
//   and the place of the one candidate says so, and the notes and any other suggestion stay. The
//   question is not asked without that candidate, and the suggestion then stays.
#[test]
fn the_advice_on_the_call_syntax_goes_by_its_candidate() {
    let place = Span::with_root_ctxt(BytePos(3), BytePos(8));
    let one = "the candidate is defined in the trait `shop::Greeter`";
    let of_impl = "the candidate is defined in an impl for the type `App`";
    let several = "candidate #1 is defined in the trait `Greeter`";
    for (note, is_wrong, kept) in [
        (one, true, vec!["right"]),
        (one, false, vec!["String::greet()", "right"]),
        (of_impl, true, vec!["String::greet()", "right"]),
        (several, true, vec!["String::greet()", "right"]),
    ] {
        let mut advice = suggestion(&["String::greet()"]);
        advice.msg = "use associated function syntax instead".into();
        let mut diag = DiagInner::new(Level::Error, "a method");
        diag.suggestions = Suggestions::Enabled(vec![advice, suggestion(&["right"])]);
        let mut candidate = subdiag(Sublevel::Note, note.to_owned());
        candidate.span = MultiSpan::from_span(place);
        diag.children = vec![subdiag(Sublevel::Note, "found".to_owned()), candidate];
        drop_associated_syntax_advice(&mut diag, |trait_path, function| {
            assert_eq!((trait_path, function), ("shop::Greeter", place));
            is_wrong
        });
        let expected = kept.into_iter().map(|snippet| vec![snippet]).collect();
        assert_eq!(shown(&diag), (expected, false), "{note}, {is_wrong}");
        assert_eq!(diag.children.len(), 2);
    }
}
