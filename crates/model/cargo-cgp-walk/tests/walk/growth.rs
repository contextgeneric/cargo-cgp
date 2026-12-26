//! How far the walk follows a lookup that grows, over programs whose lookup grows in two branches.

use cargo_cgp_walk::{
    CanFollowGrowth as _, CanKeepNode as _, CanWalk as _, KnownLoops, MAX_GROWTH, MAX_SIZE,
    SubResult,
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
        &result.cut,
        Some(WiringOverflow::Growing { larger: Some(larger), growing: Some(_) })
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
    assert!(is_named(&result), "{:?}", result.cut);
    assert!(result.incomplete);
}

// Property: a cause beside the lookup that grows stays, before it and after it, and however many
//   steps of another provider lead there.
#[test]
fn a_cause_beside_a_lookup_that_grows_stays() {
    for other in ["Bad", "Step"] {
        for ty in [Pair("Grow", other), Pair(other, "Grow")] {
            let cx = program(branching);
            let result = walk(&cx, shown(ty));
            assert_eq!(causes(&result), ["HasField<name> of App"], "{ty:?}");
            assert!(result.incomplete, "{ty:?}");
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
    cx.learn_loop(&path, &mut loops);
    let next = step(3);
    let cut = cx.resolve_node(next, None, APP, &path, 3, &mut loops);
    let unnamed = WiringOverflow::Growing {
        larger: None,
        growing: None,
    };
    assert_eq!(cut.cut, Some(unnamed));
    cx.keep_node((next, APP), SubResult::<TestFactCx>::empty(next));
    let kept = cx.resolve_node(next, None, APP, &path, 3, &mut loops);
    assert_eq!(kept.cut, None);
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
    assert!(is_named(&result), "{:?}", result.cut);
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
        assert_eq!(early.cut, deep.cut, "{ty:?}");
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
        assert_eq!(result.cut, None);
        assert!(!result.incomplete);
    }
}

// Concern: such a chain can still pass a size at which its labels fill the memory.
// Handled: a requirement of more than `MAX_SIZE` parts ends its branch, whatever it holds.
// Property: the limit is on the parts of the requirement alone.
#[test]
fn a_requirement_too_large_to_write_ends_its_branch() {
    let cx = TestFactCx {
        sizes: |ty| match ty {
            Nested(size) => size as usize,
            _ => 0,
        },
        held: |_, _| false,
        ..program(branching)
    };
    let limit = u32::try_from(MAX_SIZE).expect("a small limit");
    assert!(!cx.grows_without_end(&[], shown(Nested(limit))));
    assert!(cx.grows_without_end(&[], shown(Nested(limit + 1))));
}
