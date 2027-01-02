//! How far the walk follows a lookup that grows, or that goes on beyond a limit of the walk, over
//! programs whose lookup goes on in two branches.

use std::cell::Cell;

use cargo_cgp_walk::{
    CanFollowGrowth as _, CanKeepNode as _, CanWalk as _, KnownLoops, LoopEnd, MAX_GROWTH,
    SubResult, WalkEnd, rounds_before_end,
};
use cargo_cgp_wiring_overflow::WiringOverflow;

use crate::walk::fact_cx::TestTy::{Named, Nested, Pair};
use crate::walk::fact_cx::{TestBound, TestFactCx, TestTy, bound, program};
use crate::walk::shop::{APP, causes, paths, shown, walk};

/// `App` shows a `Grow` by `ShowGrow`, which needs two larger ones, and any other type by
/// `ShowAll`: a pair needs both of its types, a `Step` the next one, and a `Bad` a field.
fn branching(node: TestBound) -> Option<Vec<TestBound>> {
    let ty = |name| {
        if name == "Grow" {
            Nested(0)
        } else {
            Named(name)
        }
    };
    let needs = match (node.trait_name, node.ty, node.args) {
        ("CanShow", APP, [Some(shown), _]) => vec![bound("Shower", APP, &[APP, shown])],
        ("Shower", APP, [_, Some(shown @ Nested(_))]) => {
            vec![bound("Shower", Named("ShowGrow"), &[APP, shown])]
        }
        ("Shower", APP, [_, Some(shown)]) => {
            vec![bound("Shower", Named("ShowAll"), &[APP, shown])]
        }
        ("Shower", Named("ShowGrow"), [_, Some(Nested(depth))]) => {
            vec![shown(Nested(depth + 1)), shown(Nested(depth + 2))]
        }
        ("Shower", Named("ShowAll"), [_, Some(of)]) => match of {
            Pair(first, second) => vec![shown(ty(first)), shown(ty(second))],
            Named("Step") => vec![shown(Named("Next"))],
            Named("Next") => vec![shown(Named("Last"))],
            Named("Last") => vec![shown(Named("Bad"))],
            _ => vec![bound("HasField", APP, &[Named("name")])],
        },
        _ => return None,
    };
    Some(needs)
}

/// Whether the reason of `result` is the lookup that grows from a `Grow`, with its names.
fn is_named(result: &SubResult<TestFactCx>) -> bool {
    matches!(
        &result.end,
        WalkEnd::Cut(WiringOverflow::Growing { larger: Some(larger), growing: Some(_) })
            if larger == "CanShow<Grow<Grow>>"
    )
}

// Concern: a subtree that a guard cuts is never kept, so a walk that goes through both branches
//   again at each step would double at each, and never end.
// Handled: after the first cut, the walk goes through the loop no third time in a later branch.
// Property: a lookup that grows in two branches ends below a cap of 100, with the names of its
//   first two steps.
// Reaches: a program on which no requirement overflows, so that the walk goes down to the cap.
#[test]
fn a_lookup_that_grows_in_two_branches_ends() {
    let cx = TestFactCx {
        depth_cap: 100,
        ..program(branching)
    };
    let result = walk(&cx, shown(Nested(0)));
    assert!(is_named(&result), "{:?}", result.end);
}

// Property: a cause beside the lookup that grows stays, before it and after it, and however many
//   steps of another provider lead there. The result names what grows beside it.
#[test]
fn a_cause_beside_a_lookup_that_grows_stays() {
    for other in ["Bad", "Step"] {
        for ty in [Pair("Grow", other), Pair(other, "Grow")] {
            let cx = program(branching);
            let result = walk(&cx, shown(ty));
            assert_eq!(causes(&result), ["HasField<name> of App"], "{ty:?}");
            assert_eq!(result.end.loop_end(), Some(LoopEnd::Grows), "{ty:?}");
            assert_eq!(result.growing.as_deref(), Some("CanShow<Grow<Grow>>"));
        }
    }
}

/// `branching`, where `ShowGrow` also needs a field, after the larger types.
fn lacking(node: TestBound) -> Option<Vec<TestBound>> {
    let mut needs = branching(node)?;
    if node.ty == Named("ShowGrow") {
        needs.push(bound("HasField", APP, &[Named("size")]));
    }
    Some(needs)
}

// Property: what the provider of the lookup lacks is reported once, by the route from the first
//   step, in two branches as in one.
#[test]
fn what_the_growing_provider_lacks_is_reported_once() {
    let result = walk(&program(lacking), shown(Nested(0)));
    let route = [
        "CanShow<Grow> of App",
        "Shower<App, Grow> of ShowGrow",
        "HasField<size> of App",
    ];
    assert_eq!(paths(&result), [route]);
}

// Property: a kept result is used below a loop that the walk knows, since it costs nothing.
#[test]
fn a_kept_result_is_used_below_a_known_loop() {
    let cx = program(branching);
    let step = |depth| bound("Shower", Named("ShowGrow"), &[APP, Nested(depth)]);
    let path = [step(0), step(1), step(2)];
    let mut loops = KnownLoops::default();
    cx.learn_loop(&path, LoopEnd::Grows, &mut loops);
    let next = step(3);
    let cut = cx.resolve_node(next, None, APP, &path, 3, &mut loops);
    let unnamed = WiringOverflow::Growing {
        larger: None,
        growing: None,
    };
    assert_eq!(cut.end, WalkEnd::Cut(unnamed));
    cx.keep_node((next, APP), SubResult::<TestFactCx>::empty(next));
    let kept = cx.resolve_node(next, None, APP, &path, 3, &mut loops);
    assert_eq!(kept.end, WalkEnd::Complete);
}

// Concern: each round costs the trait solver a search to its limit, so 85 rounds to the depth cap
//   take many seconds.
// Handled: the walk stops at a requirement that has grown over three rounds once the solver gives
//   up on it.
// Property: a requirement grows without an end when it holds three earlier ones of its stage, and
//   the solver gives up on it. A chain that shrinks, one of two rounds, one that holds none of the
//   earlier ones, and one that the solver can answer are followed.
#[test]
fn a_requirement_grows_without_an_end_when_the_solver_gives_up_too() {
    let gives_up = TestFactCx {
        overflowing: |_| true,
        ..program(branching)
    };
    let answers = program(branching);
    let path = |sizes: &[u32]| -> Vec<_> {
        let steps = sizes.iter();
        steps
            .flat_map(|&size| {
                [
                    shown(Nested(size)),
                    bound("Shower", APP, &[APP, Nested(size)]),
                ]
            })
            .collect()
    };
    let at = |size| shown(Nested(size));
    assert!(gives_up.grows_without_end(&path(&[0, 1, 2]), at(3)));
    assert!(gives_up.grows_without_end(&path(&[9, 0, 1, 2]), at(3)));
    assert!(!answers.grows_without_end(&path(&[0, 1, 2]), at(3)));
    for (above, next) in [
        (vec![4, 3, 2], 1),
        (vec![0, 1, 2], 2),
        (vec![1, 2], 3),
        (vec![], 1),
    ] {
        assert!(
            !gives_up.grows_without_end(&path(&above), at(next)),
            "{above:?}, then {next}"
        );
    }
    let uses_up = TestFactCx {
        held: |_, _| false,
        ..gives_up
    };
    assert!(!uses_up.grows_without_end(&path(&[0, 1, 2]), at(3)));
}

// Concern: a lookup that swaps its parts at each step holds none of the one before it.
// Handled: the last twelve requirements of the stage are read, and not the last three.
// Property: a requirement that holds three of the last `GROWTH_WINDOW` ones of its stage grows
//   without an end, wherever they stand among them. One further up does not count.
#[test]
fn a_lookup_that_takes_turns_grows_without_an_end() {
    // The forms take turns: a type holds another one of the same form alone.
    let taking_turns = |turns: u32| {
        let held: fn(TestBound, TestBound) -> bool = match turns {
            2 => |earlier, later| held_in_turn(2, earlier, later),
            4 => |earlier, later| held_in_turn(4, earlier, later),
            _ => |earlier, later| held_in_turn(5, earlier, later),
        };
        let cx = TestFactCx {
            held,
            overflowing: |_| true,
            ..program(branching)
        };
        let path: Vec<_> = (0..30).map(|size| shown(Nested(size))).collect();
        cx.grows_without_end(&path, shown(Nested(30)))
    };
    assert!(taking_turns(2));
    assert!(taking_turns(4));
    assert!(!taking_turns(5));
}

/// Whether `later` holds `earlier` where the forms of a `Nested` repeat after `turns` steps.
fn held_in_turn(turns: u32, earlier: TestBound, later: TestBound) -> bool {
    match (earlier.args, later.args) {
        ([Some(Nested(earlier)), _], [Some(Nested(later)), _]) => {
            earlier < later && (later - earlier).is_multiple_of(turns)
        }
        _ => false,
    }
}

// Concern: a type that doubles at each step would be written out in full in the label of each, and
//   the solver does not give up on it where the provider also lacks a field.
// Handled: a requirement that has grown out of three earlier ones by more than `MAX_GROWTH` parts
//   ends its branch.
// Property: without a sign from the solver, a requirement grows without an end exactly when it
//   holds three earlier ones and is larger than the first of them by more than `MAX_GROWTH` parts.
//   One that was as large before is followed.
#[test]
fn a_requirement_that_outgrows_the_limit_ends_its_branch() {
    // The depth of a type stands for its size.
    let cx = TestFactCx {
        sizes: |ty| match ty {
            Nested(size) => size as usize,
            _ => 1,
        },
        ..program(branching)
    };
    let limit = u32::try_from(MAX_GROWTH).expect("a small limit");
    for (above, next, expected) in [
        ([10, 20, 30], 10 + limit + 1, true),
        ([10, 20, 30], 10 + limit, false),
        ([limit, 2 * limit, 3 * limit], 4 * limit, true),
        ([3 * limit, 3 * limit, 3 * limit], 3 * limit, false),
        ([4 * limit, 3 * limit, 2 * limit], limit, false),
    ] {
        let path = above.map(|size| shown(Nested(size)));
        let found = cx.grows_without_end(&path, shown(Nested(next)));
        assert_eq!(found, expected, "{above:?}, then {next}");
    }
}

// Property: what the provider of a lookup that doubles lacks is reported by the route from the
//   first step, though the solver never gives up, and the lookup is named by its first two steps.
// Reaches: a cap at which the last type would have 2^33 parts.
#[test]
fn a_lookup_that_doubles_ends_by_its_size() {
    let cx = TestFactCx {
        sizes: |ty| match ty {
            Nested(depth) => 1_usize << depth,
            _ => 1,
        },
        depth_cap: 100,
        ..program(lacking)
    };
    let result = walk(&cx, shown(Nested(0)));
    assert!(is_named(&result), "{:?}", result.end);
    assert_eq!(causes(&result), ["HasField<size> of App"]);
    let deepest = result.reachable.iter().flat_map(|node| node.args).flatten();
    let deepest = deepest.filter_map(|arg| match arg {
        Nested(depth) => Some(depth),
        _ => None,
    });
    assert!(
        deepest
            .max()
            .is_some_and(|depth| 1 << depth <= 8 * MAX_GROWTH)
    );
}

// Property: a lookup that the solver gives up on has the same names and causes as one that the walk
//   follows to the depth cap.
#[test]
fn an_early_end_changes_neither_the_names_nor_the_causes() {
    for ty in [Nested(0), Pair("Grow", "Step"), Pair("Step", "Grow")] {
        let deep = program(lacking);
        let early = TestFactCx {
            overflowing: |node| node.args.iter().any(|arg| matches!(arg, Some(Nested(_)))),
            ..program(lacking)
        };
        let (deep, early) = (walk(&deep, shown(ty)), walk(&early, shown(ty)));
        assert_eq!(paths(&early), paths(&deep), "{ty:?}");
        assert_eq!(early.end, deep.end, "{ty:?}");
        assert!(early.reachable.len() < deep.reachable.len(), "{ty:?}");
    }
}

/// `App` shows a `Grow` by `ShowGrow`, which needs a larger one, until the fourteenth lacks a
/// field.
fn ending(node: TestBound) -> Option<Vec<TestBound>> {
    match (node.trait_name, node.ty, node.args) {
        ("Shower", Named("ShowGrow"), [_, Some(Nested(14))]) => {
            Some(vec![bound("HasField", APP, &[Named("name")])])
        }
        ("Shower", Named("ShowGrow"), [_, Some(Nested(depth))]) => {
            Some(vec![shown(Nested(depth + 1))])
        }
        _ => branching(node),
    }
}

// Concern: a chain that uses up a list can grow in another part at each step, as one that doubles
//   its state. Cut by its size, or because the solver gives up on it, it would lose its cause, or
//   read as a lookup without an end.
// Handled: its requirements do not hold the earlier ones, since the list gets shorter.
// Property: such a chain is followed to its cause, whichever sign speaks for a cut.
// Reaches: fourteen steps, after which the type has 2^14 parts, more than `MAX_GROWTH`.
#[test]
fn a_chain_that_grows_and_ends_keeps_its_cause() {
    let sizes: fn(TestTy) -> usize = |ty| match ty {
        Nested(depth) => 1_usize << depth,
        _ => 1,
    };
    assert!(sizes(Nested(14)) > MAX_GROWTH);
    for overflowing in [|_: TestBound| false, |_: TestBound| true] {
        let cx = TestFactCx {
            sizes,
            held: |_, _| false,
            overflowing,
            depth_cap: 100,
            ..program(ending)
        };
        let result = walk(&cx, shown(Nested(0)));
        assert_eq!(causes(&result), ["HasField<name> of App"]);
        assert_eq!(result.end, WalkEnd::Complete);
    }
}

thread_local! {
    /// How many requirements the walk of this test has gone into.
    static ENTERED: Cell<usize> = const { Cell::new(0) };
}

/// `lacking`, which counts the requirements that the walk goes into, and fails past a limit. A walk
/// that doubles at each step would otherwise never end.
fn counted(node: TestBound) -> Option<Vec<TestBound>> {
    let entered = ENTERED.get() + 1;
    ENTERED.set(entered);
    assert!(entered <= 20 * 100, "the walk goes through its loop again");
    lacking(node)
}

// Concern: a long lookup that nothing shows to grow, such as one that uses up a list, can ask for
//   the rest in two branches. A walk that gave it up and forgot the loop would double at each step,
//   and never end.
// Handled: its loop is learned as that of a lookup that grows is.
// Property: the walk goes into at most twenty requirements for each step to the depth cap, and says
//   that it gave the lookup up. What each step lacks is reported once, by the nearest route.
// Reaches: a program without a sign of growth, so that the walk goes down to the cap of 100.
#[test]
fn a_lookup_that_is_given_up_in_two_branches_ends() {
    ENTERED.set(0);
    let cx = TestFactCx {
        held: |_, _| false,
        depth_cap: 100,
        ..program(counted)
    };
    let result = walk(&cx, shown(Nested(0)));
    assert_eq!(result.end, WalkEnd::GivenUp);
    assert_eq!(result.growing, None, "nothing shows that it grows");
    let route = [
        "CanShow<Grow> of App",
        "Shower<App, Grow> of ShowGrow",
        "HasField<size> of App",
    ];
    assert_eq!(paths(&result), [route]);
    assert!(ENTERED.get() > 100, "the walk went down to the cap");
}

/// `App` shows a `Grow` by `ShowGrow`, which needs a larger one, and asks each type to be named.
fn naming(node: TestBound) -> Option<Vec<TestBound>> {
    match (node.trait_name, node.ty, node.args) {
        ("Shower", Named("ShowGrow"), [_, Some(ty @ Nested(depth))]) => {
            Some(vec![bound("IsNamed", ty, &[]), shown(Nested(depth + 1))])
        }
        _ => branching(node),
    }
}

// Concern: a kept part is used again below other nodes, so a count from the start of the walk would
//   be wrong there.
// Handled: each node puts its own stage before the routes that it hands up.
// Property: the route to a cause has the stage of every node from the seed to the node that has the
//   cause, in their order, and so tells the round that the cause is in, also when a kept part is
//   used again below another node. `required` is the trait that the cause is about.
#[test]
fn a_cause_knows_its_trait_and_its_round() {
    let cx = program(naming);
    let stages = [cx.stage_of(bound("Shower", Named("ShowGrow"), &[APP, Nested(0)]))];
    let rounds = |result: &SubResult<TestFactCx>| -> Vec<_> {
        let causes = result.causes.iter();
        causes
            .map(|cause| (cause.required, rounds_before_end(&cause.route, &stages)))
            .collect()
    };
    // The walk from a seed leaves the later rounds out, so this one starts at a node.
    let seed = shown(Nested(0));
    let result = cx.resolve_node(seed, None, APP, &[], 0, &mut KnownLoops::default());
    let found = rounds(&result);
    assert!(found.len() > 3, "{found:?}");
    for (round, cause) in found.iter().enumerate() {
        assert_eq!(*cause, ("IsNamed", round));
    }

    // The field that `Bad` needs is found once, and then taken from the cache one step further
    // down.
    let cx = program(branching);
    let nodes = |ty| {
        [
            shown(ty),
            bound("Shower", APP, &[APP, ty]),
            bound("Shower", Named("ShowAll"), &[APP, ty]),
        ]
    };
    let bad = nodes(Named("Bad"));
    let field = bound("HasField", APP, &[Named("name")]);
    for above in [vec![], nodes(Named("Last")).to_vec()] {
        let seed = above.first().copied().unwrap_or(bad[0]);
        let result = walk(&cx, seed);
        let route = above.into_iter().chain(bad).chain([field]);
        let route: Vec<_> = route.map(|node| cx.stage_of(node)).collect();
        assert_eq!(result.causes[0].route, route);
        assert!(cx.kept_node(&(bad[0], APP)).is_some());
    }
}

/// `naming`, where the third type also has to be sized, and each type needs a named field of `App`
/// beside it.
fn naming_and_more(node: TestBound) -> Option<Vec<TestBound>> {
    let mut needs = naming(node)?;
    if let ("Shower", Named("ShowGrow"), [_, Some(ty)]) = (node.trait_name, node.ty, node.args) {
        if ty == Nested(2) {
            needs.push(bound("IsSized", ty, &[]));
        }
        needs.push(bound("HasField", APP, &[Named("size")]));
    }
    Some(needs)
}

// Concern: the filter on later rounds could take a mistake with it that no earlier round shows, or
//   a cause that has nothing to do with the lookup.
// Handled: only a cause on the same trait in an earlier round leaves one out, and a way beside the
//   loop is in no round of it.
// Property: a lookup that grows shows the causes of its first round, in their order, a cause of a
//   later round on a trait that no earlier one lacks, and each cause beside the lookup.
#[test]
fn a_growing_lookup_shows_its_first_round() {
    let first = [
        "IsNamed of Grow",
        "IsSized of Grow<Grow<Grow>>",
        "HasField<size> of App",
    ];
    let result = walk(&program(naming_and_more), shown(Nested(0)));
    let mut found = causes(&result);
    found.sort_unstable();
    let mut expected = first.to_vec();
    expected.sort_unstable();
    assert_eq!(found, expected);

    let beside = walk(&program(naming_and_more), shown(Pair("Step", "Grow")));
    let found = causes(&beside);
    assert!(found.contains(&"HasField<name> of App"), "{found:?}");
    assert_eq!(found.len(), 1 + first.len(), "{found:?}");
}

// Concern: each step of a long lookup that uses up a list can lack a trait of its own item.
// Handled: the filter is for a lookup that grows alone.
// Property: a lookup that is given up keeps the cause of every step.
#[test]
fn a_lookup_that_is_given_up_keeps_every_cause() {
    let cx = TestFactCx {
        held: |_, _| false,
        ..program(naming)
    };
    let result = walk(&cx, shown(Nested(0)));
    assert_eq!(result.end, WalkEnd::GivenUp);
    let named = result
        .causes
        .iter()
        .filter(|cause| cause.required == "IsNamed");
    assert!(named.count() > 3);
}

/// `branching` in one branch, where the first type needs a field of `App`, and each larger one
/// another field.
fn labelling(node: TestBound) -> Option<Vec<TestBound>> {
    match (node.trait_name, node.ty, node.args) {
        ("CanShow", APP, [Some(Named("Loop")), _]) => Some(vec![shown(Named("Loop"))]),
        ("Shower", Named("ShowGrow"), [_, Some(Nested(depth))]) => {
            let read = if depth == 0 { "volume" } else { "pitch" };
            Some(vec![
                bound("HasField", APP, &[Named(read)]),
                shown(Nested(depth + 1)),
            ])
        }
        _ => branching(node),
    }
}

// Concern: two missing fields are causes on one trait, so the filter would take the one that only
//   the larger types read for a repeat of the first.
// Handled: a cause that comes back unchanged in a further round does not grow, and stays.
// Property: a lookup that grows shows both fields, each once and by its nearest route, also beside
//   a cycle, which wins as the end of the walk.
#[test]
fn a_cause_that_comes_back_unchanged_stays() {
    for (ty, above) in [(Nested(0), 0), (Pair("Loop", "Grow"), 2)] {
        let result = walk(&program(labelling), shown(ty));
        let fields = ["HasField<volume> of App", "HasField<pitch> of App"];
        assert_eq!(causes(&result), fields, "{ty:?}");
        let lengths: Vec<_> = paths(&result).iter().map(Vec::len).collect();
        assert_eq!(lengths, [above + 3, above + 5], "{ty:?}");
        assert!(result.growing.is_some(), "{ty:?}");
    }
}
