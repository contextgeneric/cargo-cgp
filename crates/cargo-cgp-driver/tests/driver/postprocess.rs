//! Tests for the context over which the driver post-processes a diagnostic, and for the pass over a
//! diagnostic's span labels in place.

use cargo_cgp_driver::emitter::PostprocessMultispan as _;
use cargo_cgp_driver::emitter_context::MessageCx;
use cargo_cgp_postprocess::PostprocessText as _;
use cargo_cgp_strip_paths::AmbiguousNames;
use cargo_cgp_text_pass::Origin;
use rustc_errors::{DiagMessage, MultiSpan};

use crate::driver::source::with_source;

/// The source the spans point into: the label sits on `width`, bytes 29 to 34, and the unlabelled
/// context line rustc shows above it is the `fn` at bytes 0 to 2.
const SOURCE: &str = "fn area(shape: &Shape) {\n    width\n}\n";

// Property: the driver's context runs every pass, each on the form that an earlier one leaves: the
// symbols before the path, the list, and the missing field that hold one.
// Relies on: the passes in this order, by the tests of `cargo-cgp-postprocess`.
#[test]
fn the_drivers_context_lists_every_pass_in_order() {
    let cx = MessageCx {
        origin: Origin::Untransformed,
        has_field_impls: true,
        ambiguous: &AmbiguousNames::default(),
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
    ] {
        assert_eq!(
            cx.postprocess_text(&raw).as_deref(),
            Some(readable),
            "{raw}"
        );
    }
}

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
