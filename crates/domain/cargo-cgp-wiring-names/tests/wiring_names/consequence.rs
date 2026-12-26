//! Tests for recognizing an overflow that follows from a wiring name that does not resolve.
//!
//! A wiring entry whose key or value names nothing leaves its context unable to use the component.
//! A later use reports an `E0275` overflow on that requirement. The name-resolution pass records
//! the requirement without the component's parameters (`Person: CanGreet`), and the emitter drops
//! an overflow on it, with whatever parameters the component takes, as the entry's consequence
//! (`cgp-knowledge-base/cargo-cgp/implementation/reshapes/wiring-names.md`).

use cargo_cgp_stage::{UnprovableContext, UnprovableRequirement};
use cargo_cgp_wiring_names::is_unresolved_wiring_overflow;

/// The requirements recorded for one unresolved name on `context`: the consumer trait for a call,
/// and the check form for a check.
fn recorded_for(context: UnprovableContext) -> Vec<UnprovableRequirement> {
    ["CanGreet", "CanUseComponent<GreeterComponent"]
        .map(|required| UnprovableRequirement {
            context: context.clone(),
            required: required.to_owned(),
        })
        .to_vec()
}

/// The requirements recorded for an entry of `Person`.
fn recorded() -> Vec<UnprovableRequirement> {
    recorded_for(UnprovableContext::Exactly("Person".to_owned()))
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

// Property: for a context with parameters, an overflow on each of its instances is dropped, for a
//   call and for a check, and one on another type is kept. Recorded for itself alone, the context
//   covers no instance.
// Relies on: the tests of `is_instance_of_type`.
// Concern: the type of a closure holds a `: `, as the requirement does after its context.
// Handled: the context ends before the recorded trait.
#[test]
fn an_overflow_on_an_instance_of_a_generic_context_is_dropped() {
    let any = recorded_for(UnprovableContext::AnyInstanceOf {
        context: "App<T>".to_owned(),
        params: vec!["T".to_owned()],
    });
    let itself = recorded_for(UnprovableContext::Exactly("App<T>".to_owned()));
    for (requirement, of_any, of_itself) in [
        ("App<u32>: CanGreet", true, false),
        ("App<T>: CanGreet", true, true),
        (
            "App<u32>: CanUseComponent<GreeterComponent, (u8,)>",
            true,
            false,
        ),
        (
            "App<{closure@src/main.rs:13:19: 13:26}>: CanGreet<u8>",
            true,
            false,
        ),
        ("AppStore<u32>: CanGreet", false, false),
        // The compiler leaves out an argument that is the default of its parameter.
        ("App: CanGreet", true, false),
        ("Shop: CanGreet", false, false),
        ("App<u32>: CanGreetAll", false, false),
        ("App<u32>: CanUseComponent<GreeterComponents>", false, false),
    ] {
        let message = format!("overflow evaluating the requirement `{requirement}`");
        let drops = |recorded: &[_]| is_unresolved_wiring_overflow(&message, recorded);
        assert_eq!(
            (drops(&any), drops(&itself)),
            (of_any, of_itself),
            "{requirement}"
        );
    }
}
