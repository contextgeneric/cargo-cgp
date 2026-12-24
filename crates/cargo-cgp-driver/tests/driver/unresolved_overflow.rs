//! Tests for recognizing an overflow that follows from a wiring value that does not resolve.
//!
//! A wiring entry whose value names nothing leaves its context unable to use the component, and a
//! later use reports an `E0275` overflow on that requirement. The name-resolution pass records the
//! requirement without the component's parameters (`Person: CanGreet`), and the emitter drops an
//! overflow on it, with whatever parameters the component takes, as the entry's consequence
//! (`cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-names.md`).

use cargo_cgp_driver::detect::is_unresolved_wiring_overflow;

/// The requirements recorded for one unresolved value: the consumer trait for a call, and the
/// check form for a check.
fn recorded() -> Vec<String> {
    vec![
        "Person: CanGreet".to_owned(),
        "Person: CanUseComponent<GreeterComponent".to_owned(),
    ]
}

/// Whether an overflow on `requirement` follows from the recorded requirements.
fn drops(requirement: &str) -> bool {
    is_unresolved_wiring_overflow(
        &format!("overflow evaluating the requirement `{requirement}`"),
        &recorded(),
    )
}

// Property: for all recorded requirements r and parameter lists p (empty, a consumer trait's `<…>`,
//   or the rest of a check's `>` or `, …>`), an `E0275` on r followed by p is dropped.
#[test]
fn an_overflow_on_a_recorded_requirement_is_dropped() {
    assert!(drops("Person: CanGreet"), "the bare requirement");
    assert!(
        drops("Person: CanGreet<u32>"),
        "a consumer trait's arguments"
    );
    assert!(
        drops("Person: CanUseComponent<GreeterComponent>"),
        "a check of a component without parameters",
    );
    assert!(
        drops("Person: CanUseComponent<GreeterComponent, (u32,)>"),
        "a check of a component with parameters",
    );
}

// Concern: a requirement whose trait name only begins with a recorded one, or another context's,
//   could be dropped as if it were the entry's consequence.
// Handled: the recorded text must end where a parameter list begins, or at the end.
#[test]
fn an_overflow_on_another_requirement_is_kept() {
    assert!(!drops("Person: CanGreetAll"), "a longer trait name");
    assert!(!drops("PersonalApp: CanGreet"), "another context");
    assert!(!drops("App: CanGreet"), "a context no entry recorded");
}

// Property: with nothing recorded, no overflow is dropped.
#[test]
fn nothing_recorded_drops_nothing() {
    let message = "overflow evaluating the requirement `Person: CanGreet`";
    assert!(
        !is_unresolved_wiring_overflow(message, &[]),
        "no entry left a requirement unprovable",
    );
}

// Property: only a message that quotes its requirement whole, as rustc's overflow does, is the
//   entry's consequence.
// Concern: the requirement is cut at the closing backtick, so another text around it could match.
// Handled: the message must open with rustc's phrase and end with the backtick.
#[test]
fn a_message_of_another_form_is_kept() {
    for message in [
        "overflow evaluating the requirement `Person: CanGreet` again",
        "overflow evaluating whether `Person: CanGreet`",
        "`Person: CanGreet`",
    ] {
        let kept = !is_unresolved_wiring_overflow(message, &recorded());
        assert!(kept, "{message}");
    }
}
