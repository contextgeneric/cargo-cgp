//! Tests for the suggestions that no edit of an attribute macro's call can apply, over the spans
//! that the compiler gave an expansion.

use cargo_cgp_rustc_diag::drop_attribute_splices;
use cargo_cgp_rustc_testing::{definition_of, with_tcx};
use rustc_errors::{
    Applicability, CodeSuggestion, DiagInner, Level, Substitution, SubstitutionPart,
    SuggestionStyle, Suggestions,
};
use rustc_span::{BytePos, Span};

/// Whether a diagnostic whose one suggestion writes `snippet` at `span` keeps it.
fn keeps(span: Span, snippet: &str) -> bool {
    let mut diag = DiagInner::new(Level::Error, "implicit elided lifetime not allowed here");
    let parts = vec![SubstitutionPart {
        span,
        snippet: snippet.to_owned(),
    }];
    diag.suggestions = Suggestions::Enabled(vec![CodeSuggestion {
        substitutions: vec![Substitution { parts }],
        msg: "indicate the anonymous lifetime".into(),
        style: SuggestionStyle::ShowAlways,
        applicability: Applicability::MachineApplicable,
    }]);
    drop_attribute_splices(&mut diag);
    matches!(diag.suggestions, Suggestions::Enabled(suggestions) if !suggestions.is_empty())
}

// Property: a suggestion goes exactly when it inserts text between the `#` and the `[` of an
//   attribute macro, or right after its `]`, at a span that the macro's expansion carries.
// Concern: a macro can give its own span to a token of its argument, and an edit there is one of
//   the program's code.
// Handled: only the two places that hold no argument count.
#[test]
fn an_insertion_goes_where_no_argument_of_the_attribute_is() {
    let items = "use cgp::prelude::*;
        #[cgp_component(Greeter)]
        pub trait CanGreet { fn greet(&self); }";
    with_tcx(items, |tcx| {
        let mut blanket = tcx.all_impls(definition_of(tcx, "Greeter"));
        let of_macro = tcx.def_span(blanket.next().expect("an impl that the macro wrote"));
        assert!(of_macro.from_expansion(), "{of_macro:?}");
        let attribute = of_macro.ctxt().outer_expn_data().call_site;
        let (start, end) = (attribute.lo(), attribute.hi());
        let insertion = |at| Span::new(at, at, of_macro.ctxt(), None);
        for (at, kept) in [
            (start, true),
            (start + BytePos(1), false),
            (start + BytePos(2), true),
            (end - BytePos(1), true),
            (end, false),
        ] {
            assert_eq!(keeps(insertion(at), "'_, "), kept, "{:?}", at - start);
            // The same place, in code that no macro wrote.
            assert!(keeps(Span::with_root_ctxt(at, at), "'_, "));
        }
        // A replacement of the whole attribute is an edit that the program can take.
        assert!(keeps(of_macro.with_lo(start).with_hi(end), ""));
    });
}
