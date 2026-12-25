//! The step that a cut walk names as the one to change.

use cargo_cgp_walk::CanNameCut as _;
use cargo_cgp_wiring_overflow::{OverflowStep, WiringOverflow};

use crate::walk::fact_cx::TestTy::Named;
use crate::walk::fact_cx::{TestBound, TestTy, bound, program};
use crate::walk::shop::{APP, shown, step};

const U8: TestTy = Named("u8");
const VEC: TestTy = Named("Vec<App>");

/// The obligation that `provider` shows a `u8` on `App`.
fn shower(provider: &'static str) -> TestBound {
    bound("Shower", Named(provider), &[APP, U8])
}

/// The step of `ShowAll` that requires `requires` of `required_of`.
fn step_to(requires: &str, required_of: &str) -> Option<OverflowStep> {
    Some(OverflowStep {
        requires: requires.to_owned(),
        required_of: required_of.to_owned(),
        ..step("u8", "u16")
    })
}

// Property: the step is that of a provider which an entry chose, on the context or along a path.
//   No step is named for a provider inside another one, for the context's own routing, below
//   another trait, without an obligation above, or for a trait that no provider implements.
#[test]
fn the_step_is_of_a_provider_that_an_entry_chose() {
    let parent = shower("ShowAll");
    let routing = Some(shower("App"));
    let required = shown(Named("u16"));
    let on_app = step_to("CanShow<u16>", "App");
    let on_vec = step_to("CanGreet", "Vec<App>");
    let consumer = shown(U8);
    let cases = [
        (routing, parent, required, on_app.clone()),
        (Some(shower("RedirectLookup")), parent, required, on_app),
        (routing, parent, bound("CanGreet", VEC, &[]), on_vec),
        (Some(shower("Wrap")), parent, required, None),
        (Some(bound("Greeter", APP, &[APP])), parent, required, None),
        (None, parent, required, None),
        (routing, shower("App"), required, None),
        (routing, consumer, required, None),
    ];
    let cx = program(|_| None);
    for (above, parent, required, expected) in cases {
        let found = cx.provider_step(above, parent, required);
        assert_eq!(found, expected, "{above:?}, {parent:?}, {required:?}");
    }
}

// Property: a lookup that grows is named by the first obligation that a later one repeats for the
//   same trait with other types, in the words of that later one: the trait with its arguments, or
//   the type when that is what differs. Of several later ones, the first counts. The step is that
//   of the provider just above it.
#[test]
fn a_growing_lookup_is_named_by_its_first_repeat() {
    let first = shown(U8);
    let (routing, provider) = (shower("App"), shower("ShowAll"));
    let next = shown(Named("u16"));
    let on_vec = bound("CanShow", VEC, &[U8]);
    let greeted = bound("CanGreet", APP, &[]);
    let on_other = bound("CanGreet", VEC, &[]);
    let larger = Some("CanShow<u16>");
    let cases = [
        (
            vec![first, routing, provider, next],
            larger,
            step_to("CanShow<u16>", "App"),
        ),
        (
            vec![first, routing, provider, on_vec],
            Some("Vec<App>"),
            step_to("CanShow<u8>", "Vec<App>"),
        ),
        (vec![first, next], larger, None),
        (vec![first, greeted, on_other, next], larger, None),
        (vec![first, next, shown(Named("u32"))], larger, None),
        (vec![first, greeted, first], None, None),
        (vec![], None, None),
    ];
    let cx = program(|_| None);
    for (chain, larger, growing) in cases {
        let expected = WiringOverflow::Growing {
            larger: larger.map(str::to_owned),
            growing,
        };
        assert_eq!(cx.growing_lookup(&chain), expected, "{chain:?}");
    }
}
