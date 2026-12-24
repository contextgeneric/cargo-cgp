//! Tests for the context over which the driver post-processes a diagnostic, and for the edits of a
//! whole diagnostic and of its span labels in place.

use cargo_cgp_driver::emitter::{PostprocessDiag as _, PostprocessMultispan as _};
use cargo_cgp_driver::emitter_context::MessageCx;
use cargo_cgp_postprocess::PostprocessText as _;
use cargo_cgp_rustc_testing::with_source;
use cargo_cgp_strip_paths::AmbiguousNames;
use cargo_cgp_text_pass::Origin;
use rustc_errors::{DiagInner, DiagMessage, Level, MultiSpan, Style, Subdiag, Sublevel};

use crate::driver::leaf_cx::LeafCx;

/// The source the spans point into: the label sits on `width`, bytes 29 to 34, and the unlabelled
/// context line rustc shows above it is the `fn` at bytes 0 to 2.
const SOURCE: &str = "fn area(shape: &Shape) {\n    width\n}\n";

// Property: the driver's context runs every pass, each on the form that an earlier one leaves: the
// symbols before the path, the list, and the missing field that hold one, and the path before the
// list in its segment.
// Relies on: the property of `EachPass`, and what each pass makes of a text, by its crate's tests.
#[test]
fn the_drivers_context_lists_every_pass_in_order() {
    let cx = MessageCx {
        origin: Origin::Untransformed,
        has_field_impls: true,
        ambiguous: &AmbiguousNames::new([], []),
    };
    let symbol = "Symbol<1, Chars<'x', Nil>>";
    for (raw, readable) in [
        (symbol.to_owned(), r#"Symbol!("x")"#),
        (
            format!("PathCons<{symbol}, PathCons<GreeterComponent, Nil>>"),
            "Path!(@x.GreeterComponent)",
        ),
        (
            format!("Cons<Field<{symbol}, u64>, Nil>"),
            "Struct! { x: u64 }",
        ),
        (
            format!("the trait `HasField<{symbol}>` is not implemented for `App`"),
            "missing field `x` on `App`",
        ),
        (
            "PathCons<GreeterComponent, PathCons<Cons<a::Item, Nil>, Nil>>".to_owned(),
            "Path!(@GreeterComponent.Product![a::Item])",
        ),
    ] {
        assert_eq!(
            cx.postprocess_text(&raw).as_deref(),
            Some(readable),
            "{raw}"
        );
    }
}

// Property: an unmet field bound is reworded when any message of the diagnostic shows the context
// implementing `HasField` for another field, in either of rustc's phrasings, also qualified or
// split into styled fragments, and keeps rustc's wording otherwise.
#[test]
fn a_landmark_in_another_message_rewords_the_clause() {
    let kept = r#"the trait `HasField<Symbol!("x")>` is not implemented for `App`"#;
    let reworded = "missing field `x` on `App`";
    for (landmark, expected) in [
        (
            &["`App` implements trait `cgp::prelude::HasField<Tag>`"][..],
            reworded,
        ),
        (
            &["but trait `HasField<_>` ", "is", " implemented for it"],
            reworded,
        ),
        (&["required by a bound in `area`"], kept),
    ] {
        let clause =
            "the trait `HasField<Symbol<1, Chars<'x', Nil>>>` is not implemented for `App`";
        let mut diag = DiagInner::new(Level::Error, clause);
        let fragments = landmark.iter().copied();
        diag.children = vec![Subdiag {
            level: Sublevel::Note,
            messages: fragments
                .map(|text| (DiagMessage::from(text), Style::NoStyle))
                .collect(),
            span: MultiSpan::new(),
        }];

        LeafCx.postprocess_diag(&mut diag, Origin::Untransformed);

        assert_eq!(diag.messages[0].0.as_str(), Some(expected), "{landmark:?}");
    }
}

// Property: a rewritten label changes the text alone: the primary span and the context lines stay.
#[test]
fn a_rewritten_label_keeps_the_span_context() {
    with_source(SOURCE, |_, span| {
        let mut multispan = MultiSpan::from_span(span((29, 34)));
        multispan.push_span_label(span((29, 34)), "expected `cgp::prelude::Chars`");
        multispan.push_span_context(span((0, 2)));

        let cx = MessageCx {
            origin: Origin::Rewritten,
            has_field_impls: false,
            ambiguous: &AmbiguousNames::default(),
        };
        cx.postprocess_multispan(&mut multispan);

        let labels: Vec<_> = multispan
            .span_labels_raw()
            .iter()
            .map(|(_, message)| message.clone())
            .collect();
        assert_eq!(
            labels,
            vec![DiagMessage::from("expected `Chars`".to_owned())]
        );
        assert_eq!(multispan.primary_spans(), [span((29, 34))]);
        assert_eq!(multispan.span_context(), [span((0, 2))]);
    });
}
