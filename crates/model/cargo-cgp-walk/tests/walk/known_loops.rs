//! Which loops a walk learns, and when a path would go through one of them again.

use cargo_cgp_walk::{IRREGULAR_REPEATS, KnownLoops, Stage, loop_at_end};

/// The stage of the provider `head`.
fn on(head: &'static str) -> Stage<&'static str> {
    Stage {
        trait_did: "Shower",
        head: Some(head),
        on_provider: true,
    }
}

/// A stage that is on no provider.
fn plain(trait_did: &'static str) -> Stage<&'static str> {
    Stage {
        trait_did,
        head: Some("App"),
        on_provider: false,
    }
}

// Property: the loop at the end of a path is made of the providers that its rounds go through, each
//   once, and of all its stages when no round has a provider. What stands above the rounds is no
//   part of it.
#[test]
fn a_loop_is_the_providers_of_its_rounds() {
    let show = plain("CanShow");
    let cases = [
        (vec![show, on("A"), show, on("A")], vec![on("A")]),
        (
            vec![show, on("A"), show, on("B"), show, on("A"), show, on("B")],
            vec![on("A"), on("B")],
        ),
        (vec![on("Lead"), on("A"), on("A"), on("A")], vec![on("A")]),
        (vec![on("Lead"), show, show], vec![show]),
        (vec![show, on("A"), show], vec![]),
        (vec![], vec![]),
    ];
    for (path, expected) in cases {
        assert_eq!(loop_at_end(&path), expected, "{path:?}");
    }
}

// Concern: a lookup can grow without a regular round, and would then teach the walk no loop, so
//   that its branches would double the walk at each step.
// Handled: a stage that the path holds often enough counts as one of the loop.
// Property: without a regular round at the end, the loop is made of the stages that the path holds
//   at least `IRREGULAR_REPEATS` times.
#[test]
fn a_loop_without_a_regular_round_is_what_repeats_often() {
    // Between two `A`s stand one, two, three, .. others, each once.
    let others = ["B", "C", "D", "E", "F", "G", "H", "I", "J", "K"];
    let path = |rounds: usize| -> Vec<_> {
        (0..rounds)
            .flat_map(|round| {
                std::iter::once(on("A")).chain(others[..=round].iter().rev().map(|name| on(name)))
            })
            .collect()
    };
    assert_eq!(loop_at_end(&path(IRREGULAR_REPEATS - 1)), []);
    assert_eq!(loop_at_end(&path(IRREGULAR_REPEATS)), [on("A"), on("B")]);
}

// Property: a requirement starts one more round of a known loop exactly when it is a stage of the
//   loop and the path holds each of the loop's stages twice. A provider of the loop that stands on
//   another way, without the rest of the loop, does not.
#[test]
fn a_known_loop_is_repeated_after_two_whole_rounds() {
    let mut loops = KnownLoops::default();
    let two = [on("Bundle"), on("Nested")].repeat(2);
    assert!(
        !loops.is_repeated_by(&two, on("Nested")),
        "nothing is known"
    );
    loops.learn(&two);
    loops.learn(&two);
    assert_eq!(loops.loops, [[on("Bundle"), on("Nested")]], "learned once");
    loops.learn(&[on("Bundle")]);
    assert_eq!(
        loops.loops.len(),
        1,
        "a path without a loop teaches nothing"
    );
    for (path, next, expected) in [
        (two.clone(), on("Nested"), true),
        (two.clone(), on("Bundle"), true),
        (two.clone(), on("Other"), false),
        (two[..3].to_vec(), on("Nested"), false),
        ([on("Bundle"), on("Both")].repeat(5), on("Bundle"), false),
        (vec![], on("Nested"), false),
    ] {
        let found = loops.is_repeated_by(&path, next);
        assert_eq!(found, expected, "{path:?}, then {next:?}");
    }
}
