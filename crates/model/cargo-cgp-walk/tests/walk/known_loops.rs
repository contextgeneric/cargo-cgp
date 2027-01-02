//! Which loops a walk learns, and when a path would go through one of them again.

use cargo_cgp_walk::{
    IRREGULAR_REPEATS, KnownLoop, KnownLoops, LoopEnd, Stage, loop_at_end, rounds_before_end,
};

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
    let nothing = loops.end_of_repeated(&two, on("Nested"));
    assert_eq!(nothing, None, "nothing is known");
    loops.learn(&two, LoopEnd::Grows);
    loops.learn(&two, LoopEnd::Grows);
    let learned = KnownLoop {
        stages: vec![on("Bundle"), on("Nested")],
        end: LoopEnd::Grows,
    };
    assert_eq!(loops.loops, [learned], "learned once");
    loops.learn(&[on("Bundle")], LoopEnd::Grows);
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
        let found = loops.end_of_repeated(&path, next);
        let expected = expected.then_some(LoopEnd::Grows);
        assert_eq!(found, expected, "{path:?}, then {next:?}");
    }
}

// Property: a loop ends in a later branch as it did where the walk met it. Growth wins when both
//   ends were seen, in either order, and when two loops hold the next stage.
#[test]
fn a_known_loop_ends_as_it_did_before() {
    let (given_up, grows) = (LoopEnd::GivenUp, LoopEnd::Grows);
    let one = [on("Nested")].repeat(2);
    let both = [on("Bundle"), on("Nested")].repeat(2);
    for (learned, expected) in [
        (vec![(&one, given_up)], given_up),
        (vec![(&one, given_up), (&one, given_up)], given_up),
        (vec![(&one, grows)], grows),
        (vec![(&one, given_up), (&one, grows)], grows),
        (vec![(&one, grows), (&one, given_up)], grows),
        (vec![(&one, given_up), (&both, grows)], grows),
        (vec![(&one, grows), (&both, given_up)], grows),
    ] {
        let mut loops = KnownLoops::default();
        for (path, end) in &learned {
            loops.learn(path, *end);
        }
        let found = loops.end_of_repeated(&both, on("Nested"));
        assert_eq!(found, Some(expected), "{learned:?}");
    }
}

// Concern: an aggregate provider of the loop stands on every step to other causes too, so counting
//   it alone would place a cause of the first round in a later one.
// Handled: a round counts only once every stage of the loop was met.
// Property: the postcondition of `rounds_before_end`.
#[test]
fn a_round_counts_once_the_route_goes_on_from_it() {
    let show = plain("CanShow");
    let (bundle, nested, pair) = (on("Bundle"), on("Nested"), on("Pair"));
    let one = vec![nested];
    let two = vec![bundle, nested];
    for (route, stages, expected) in [
        (vec![], &one, 0),
        (vec![show, pair], &one, 0),
        (vec![show, nested], &one, 0),
        (vec![show, nested, show], &one, 0),
        (vec![show, nested, show, nested], &one, 1),
        (vec![show, nested, show, nested, pair], &one, 1),
        ([show, nested].repeat(5), &one, 4),
        (vec![bundle, nested], &two, 0),
        (vec![bundle, nested, bundle], &two, 1),
        ([bundle, nested].repeat(3), &two, 2),
        ([bundle, pair].repeat(3), &two, 0),
        (vec![bundle, pair, bundle, nested], &two, 0),
        (vec![bundle, pair, bundle, nested, bundle], &two, 1),
    ] {
        assert_eq!(rounds_before_end(&route, stages), expected, "{route:?}");
    }
}

// Property: a route is in the last round of the loop, among those that grow, that it goes through
//   most often, and in the first round when it goes through none. A loop that was given up does not
//   count.
#[test]
fn the_round_of_a_route_is_counted_by_the_loops_that_grow() {
    let nested = [on("Nested")].repeat(3);
    let both = [on("Bundle"), on("Pair")].repeat(3);
    let route = [on("Nested")].repeat(3);
    let mixed = [&route[..], &both[..]].concat();
    for (learned, route, expected) in [
        (vec![], &route, 0),
        (vec![(&nested, LoopEnd::GivenUp)], &route, 0),
        (vec![(&nested, LoopEnd::Grows)], &route, 2),
        (vec![(&nested, LoopEnd::Grows)], &both, 0),
        (
            vec![(&both, LoopEnd::Grows), (&nested, LoopEnd::GivenUp)],
            &mixed,
            2,
        ),
        (
            vec![
                (&nested[..2].to_vec(), LoopEnd::Grows),
                (&both, LoopEnd::Grows),
            ],
            &mixed,
            2,
        ),
    ] {
        let mut loops = KnownLoops::default();
        for (path, end) in &learned {
            loops.learn(path, *end);
        }
        assert_eq!(loops.round_of(route), expected, "{learned:?}, {route:?}");
    }
}
