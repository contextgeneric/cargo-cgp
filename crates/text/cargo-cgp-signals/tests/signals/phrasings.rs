//! Tests for the rustc phrasings that route the emitter's decisions. Each predicate is a *signal*,
//! not a classification, so these pin the exact wordings it matches and, as importantly, the
//! near-misses it must not.

use cargo_cgp_signals::{
    is_method_bounds_text, is_method_probe_advice_text, is_no_method_text,
    is_question_mark_cascade_text, mentions_wiring_text,
};

// Property: `mentions_wiring_text` holds for a message naming `CanUseComponent`, `IsProviderFor`,
//   or `HasField`, and not for one naming none of them (its doc).
#[test]
fn wiring_signal_matches_each_wiring_trait_and_nothing_else() {
    assert!(mentions_wiring_text(
        "the trait bound `App: CanUseComponent<GreeterComponent>` is not satisfied"
    ));
    assert!(mentions_wiring_text(
        "required for `GreetHello` to implement `IsProviderFor<GreeterComponent, App>`"
    ));
    // A use-site `E0599` names the missing `HasField` leaf but no
    // `CanUseComponent`/`IsProviderFor`, so `HasField` makes it a candidate.
    assert!(mentions_wiring_text(
        "doesn't satisfy `_: HasField<Symbol!(\"name\")>`"
    ));
    assert!(!mentions_wiring_text("mismatched types"));
}

// Property: `is_method_bounds_text` holds for the method-bounds `E0599` and not for the
//   resolution-class `E0599` (its doc).
#[test]
fn method_bounds_signal_tells_the_two_e0599_shapes_apart() {
    assert!(is_method_bounds_text(
        "the method `greet` exists for struct `Person`, but its trait bounds were not satisfied"
    ));
    // A resolution-class `E0599` must not match: running the resolver on it re-enters the
    // diagnostic context and aborts the compiler.
    assert!(!is_method_bounds_text(
        "no variant named `Blue` found for enum `Color`"
    ));
}

// Property: `is_no_method_text` holds for the method probe's message in its plain form, whatever
//   the receiver, and not for the other shapes of the `E0599` (its doc).
#[test]
fn no_method_signal_leaves_the_other_e0599_shapes() {
    for text in [
        "no method named `greet` found for struct `App` in the current scope",
        "no method named `greet` found for type parameter `&C` in the current scope",
    ] {
        assert!(is_no_method_text(text), "{text}");
    }
    for text in [
        "no variant named `Blue` found for enum `Color`",
        "no associated function or constant named `greet` found for struct `App` in the current scope",
        "the method `greet` exists for struct `App`, but its trait bounds were not satisfied",
    ] {
        assert!(!is_no_method_text(text), "{text}");
    }
}

// Property: `is_method_probe_advice_text` holds for each artifact of the method probe its doc
//   lists, and not for rustc's other suggestions or the unmet bound the diagnostic names (its doc).
#[test]
fn method_probe_advice_signal_matches_each_artifact() {
    assert!(is_method_probe_advice_text(
        "this is an associated function, not a method"
    ));
    assert!(is_method_probe_advice_text(
        "found the following associated functions; to be used as methods, functions must have a `self` parameter"
    ));
    assert!(is_method_probe_advice_text(
        "the candidate is defined in the trait `PairFormatter`"
    ));
    assert!(is_method_probe_advice_text(
        "the candidates are defined in the trait `PairFormatter`"
    ));
    // The structured suggestion's message, dropped while rustc's other suggestions stay.
    assert!(is_method_probe_advice_text(
        "use associated function syntax instead"
    ));
    assert!(!is_method_probe_advice_text(
        "the following trait defines an item `describe`, perhaps you need to restrict type parameter `Value` with it:"
    ));
    // The real unmet bound the same diagnostic carries is not probe advice: it must survive.
    assert!(!is_method_probe_advice_text(
        "trait bound `App: HasField<Symbol!(\"separator\")>` was not satisfied"
    ));
}

// Property: `is_question_mark_cascade_text` holds for rustc's `?` wording and not for another
//   message (its doc).
#[test]
fn question_mark_signal_matches_rustc_try_wording() {
    assert!(is_question_mark_cascade_text(
        "the `?` operator can only be applied to values that implement `Try`"
    ));
    assert!(!is_question_mark_cascade_text("mismatched types"));
}
