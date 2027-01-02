//! Tests for the wording of a wiring lookup that never resolves.

use cargo_cgp_wiring_overflow::{
    OverflowStep, WiringOverflow, endless_lookup_headline, wiring_overflow_help,
};

/// A cycle the walk closed at `UseContext`'s `Greeter` step.
fn use_context_cycle() -> WiringOverflow {
    WiringOverflow::Cycle {
        closing: Some(OverflowStep {
            provider: "UseContext".to_owned(),
            provider_trait: "Greeter".to_owned(),
            context: "Person".to_owned(),
            requires: "CanGreet".to_owned(),
            required_of: "Person".to_owned(),
        }),
    }
}

// Property: for all contexts and consumer traits, a cycle gives the `[CGP-E020]` headline, which
//   names both as they are given.
#[test]
fn a_cycle_has_its_headline() {
    for (context, consumer) in [
        ("Person", "CanCalculateArea"),
        ("app::Person<'_>", "metric::CanMeasure<Square>"),
    ] {
        assert_eq!(
            endless_lookup_headline(context, consumer, &use_context_cycle()),
            format!(
                "[CGP-E020] the wiring for the consumer trait `{consumer}` on context `{context}` never resolves, because the lookup leads back to itself"
            )
        );
    }
}

// Property: a growing lookup gives the `[CGP-E021]` headline, which names the first larger
//   requirement when it is known.
#[test]
fn a_growing_lookup_has_its_own_headline() {
    for (larger, reason) in [
        (
            Some("CanCalculateArea<Vec<u32>>"),
            "the lookup grows at every step (`CanCalculateArea<Vec<u32>>`, …)",
        ),
        (None, "the lookup grows at every step"),
    ] {
        let growing = WiringOverflow::Growing {
            larger: larger.map(str::to_owned),
            growing: None,
        };
        assert_eq!(
            endless_lookup_headline("Person", "CanCalculateArea", &growing),
            format!(
                "[CGP-E021] the wiring for the consumer trait `CanCalculateArea` on context `Person` never resolves, because {reason}"
            )
        );
    }
}

// Property: the help names the provider and its requirement when the walk found that step, and
// otherwise says what the replacement must not do.
#[test]
fn the_wiring_overflow_help_names_the_provider_that_closes_or_grows_the_lookup() {
    assert_eq!(
        wiring_overflow_help(&use_context_cycle()),
        "wire a provider in place of `UseContext`, which provides `Greeter` for `Person` by \
         requiring `CanGreet` on `Person` again"
    );
    assert_eq!(
        wiring_overflow_help(&WiringOverflow::Growing {
            larger: Some("CanShow<Vec<u32>>".to_owned()),
            growing: Some(OverflowStep {
                provider: "ShowNested".to_owned(),
                provider_trait: "Shower<u32>".to_owned(),
                context: "App".to_owned(),
                requires: "CanShow<Vec<u32>>".to_owned(),
                required_of: "App".to_owned(),
            }),
        }),
        "wire a provider in place of `ShowNested`, which provides `Shower<u32>` for `App` by \
         requiring `CanShow<Vec<u32>>` on `App`, a larger type at every step"
    );
    // A lookup that grows in the type the consumer trait is required of names that type.
    assert_eq!(
        wiring_overflow_help(&WiringOverflow::Growing {
            larger: Some("Vec<u32>".to_owned()),
            growing: Some(OverflowStep {
                provider: "ShowWrapped".to_owned(),
                provider_trait: "Shower".to_owned(),
                context: "u32".to_owned(),
                requires: "CanShow".to_owned(),
                required_of: "Vec<u32>".to_owned(),
            }),
        }),
        "wire a provider in place of `ShowWrapped`, which provides `Shower` for `u32` by requiring \
         `CanShow` on `Vec<u32>`, a larger type at every step"
    );
    // Without a provider step, the help says what the replacement must not do.
    assert_eq!(
        wiring_overflow_help(&WiringOverflow::Cycle { closing: None }),
        "wire the component to a provider that does not require the consumer trait it provides"
    );
    assert_eq!(
        wiring_overflow_help(&WiringOverflow::Growing {
            larger: Some("CanShow<Vec<u32>>".to_owned()),
            growing: None,
        }),
        "wire the component to a provider whose requirements do not grow with each step"
    );
}
