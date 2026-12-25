//! Tests for the suggestions that an edit keeps.

use cargo_cgp_rustc_diag::retain_substitutions;
use rustc_errors::{
    Applicability, CodeSuggestion, DiagInner, Level, Substitution, SubstitutionPart,
    SuggestionStyle, Suggestions,
};
use rustc_span::DUMMY_SP;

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
