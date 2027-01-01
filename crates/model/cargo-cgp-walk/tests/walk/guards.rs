//! The guards of the walk, and what it keeps in the cache.

use cargo_cgp_cause::ChainNode;
use cargo_cgp_walk::{
    CanKeepNode as _, CanWalk as _, KnownLoops, LoopEnd, MAX_SIZE, SubResult, WalkEnd,
};
use cargo_cgp_wiring_overflow::WiringOverflow;

use crate::walk::fact_cx::TestTy::{Error, Named, Nested, Pair};
use crate::walk::fact_cx::{Impls, TestBound, TestFactCx, TestTy, bound, program};
use crate::walk::shop::{APP, causes, cycle, field, paths, shop, shown, step, walk};

/// Whether the cache of `cx` holds the result of `node` below `context`.
fn is_kept(cx: &TestFactCx, node: TestBound, context: TestTy) -> bool {
    cx.kept_node(&(node, context)).is_some()
}

/// The cut of a lookup that grows from `ty` to `next`.
fn growing(ty: &str, next: &str) -> WiringOverflow {
    WiringOverflow::Growing {
        larger: Some(format!("CanShow<{next}>")),
        growing: Some(step(ty, next)),
    }
}

// Property: a walk that either guard cuts finds no cause on that branch, says why it was cut, is
//   marked as cut short, and is not kept, and neither is any node above the cut.
#[test]
fn a_cut_walk_is_marked_and_not_kept() {
    let cases = [
        (Named("Loop"), cycle("Loop")),
        (Nested(0), growing("Grow", "Grow<Grow>")),
    ];
    for (ty, cut) in cases {
        let cx = program(shop);
        let result = walk(&cx, shown(ty));
        assert_eq!(result.end, WalkEnd::Cut(cut), "{ty:?}");
        assert!(result.causes.is_empty(), "{ty:?}");
        let routing = bound("Shower", APP, &[APP, ty]);
        let provider = bound("Shower", Named("ShowAll"), &[APP, ty]);
        for node in [shown(ty), routing, provider] {
            assert!(!is_kept(&cx, node, APP), "{node:?}");
        }
    }
}

// Concern: two impls ask for one requirement that is a cause itself, and the cause can say which
//   impl asks for it, so the cause that one route finds must not serve the other.
// Handled: the walk does not keep such a cause, and keeps the nodes above it.
// Property: each route has the cause for its own parent.
#[test]
fn a_cause_that_reads_its_parent_is_not_kept() {
    let own = bound("HasName", APP, &[]);
    let routes = [bound("HasFirst", APP, &[]), bound("HasLast", APP, &[])];
    let cx = TestFactCx {
        own_causes: vec![own],
        ..program(|node| match node.trait_name {
            "CanGreet" => Some(vec![
                bound("HasFirst", APP, &[]),
                bound("HasLast", APP, &[]),
            ]),
            "HasFirst" | "HasLast" => Some(vec![bound("HasName", APP, &[])]),
            "HasName" => Some(vec![field("name")]),
            _ => None,
        })
    };
    let result = walk(&cx, bound("CanGreet", APP, &[]));
    let expected = [
        "HasName of App for HasFirst of App",
        "HasName of App for HasLast of App",
    ];
    assert_eq!(causes(&result), expected);
    assert!(!is_kept(&cx, own, APP));
    assert!(routes.iter().all(|&route| is_kept(&cx, route, APP)));
}

// Property: the walk stops at a node past the depth cap, and at a requirement of more than
//   `MAX_SIZE` parts. The stop is a cut that grows exactly when the node has outgrown an earlier
//   step of its stage, and is given up otherwise.
// Concern: a lookup that uses up a long list reaches a limit too, and would read as endless.
// Handled: its steps hold none of the earlier ones, since the list gets shorter.
#[test]
fn a_stop_at_a_limit_says_growth_only_with_its_sign() {
    // The depth of a type stands for its size.
    let cx = TestFactCx {
        sizes: |ty| match ty {
            Nested(size) => size as usize,
            _ => 0,
        },
        ..program(shop)
    };
    let uses_up = TestFactCx {
        sizes: cx.sizes,
        held: |_, _| false,
        ..program(shop)
    };
    let limit = u32::try_from(MAX_SIZE).expect("a small limit");
    let (cap, small) = (cx.depth_cap, 9);
    let other_stage = bound("HasName", APP, &[Nested(1)]);
    for (size, depth) in [(small, cap + 1), (limit + 1, 1)] {
        let next = shown(Nested(size));
        let end = |cx: &TestFactCx, above: &[TestBound]| {
            let stopped = cx.guard_cut(next, None, above, depth);
            stopped.expect("a stop").end.loop_end()
        };
        let smaller = shown(Nested(1));
        assert_eq!(end(&cx, &[smaller]), Some(LoopEnd::Grows), "{size}");
        for above in [vec![], vec![other_stage], vec![shown(Nested(size + 1))]] {
            assert_eq!(end(&cx, &above), Some(LoopEnd::GivenUp), "{above:?}");
        }
        assert_eq!(end(&uses_up, &[smaller]), Some(LoopEnd::GivenUp), "{size}");
    }
    for (size, depth) in [(small, cap), (limit, 1)] {
        let entered = cx.guard_cut(shown(Nested(size)), None, &[shown(Nested(1))], depth);
        assert!(entered.is_none(), "{size} at {depth}");
    }
}

// Property: a walk enters the nodes down to the depth cap, and is not complete when a node is
//   deeper.
#[test]
fn a_walk_reaches_the_depth_cap() {
    // The field that `Named` needs is four steps below it.
    for (depth_cap, found) in [(4, vec!["HasField<name> of App"]), (3, vec![])] {
        let cx = TestFactCx {
            depth_cap,
            ..program(shop)
        };
        let result = walk(&cx, shown(Named("Named")));
        assert_eq!(causes(&result), found, "a cap of {depth_cap}");
        assert_eq!(result.end != WalkEnd::Complete, depth_cap == 3);
    }
}

// Property: a requirement that differs from one above it by a lifetime alone closes a cycle, on
//   whichever of the two the lifetime stands.
#[test]
fn a_cycle_is_found_whatever_its_lifetimes() {
    let cx = program(shop);
    let node = shown(Named("Loop"));
    let lent = TestBound {
        lifetime: 1,
        ..node
    };
    assert!(matches!(walk(&cx, lent).end, WalkEnd::Cut(_)));
    for (below, above) in [(node, lent), (lent, node)] {
        let result = cx.resolve_node(below, None, APP, &[above], 1, &mut KnownLoops::default());
        let closed = WiringOverflow::Cycle { closing: None };
        assert_eq!(result.end, WalkEnd::Cut(closed));
        assert!(result.reachable.is_empty(), "the walk entered the node");
    }
    let other = shown(Named("Held"));
    assert_eq!(
        cx.resolve_node(other, None, APP, &[lent], 1, &mut KnownLoops::default())
            .end,
        WalkEnd::Complete
    );
}

// Property: past the cap, a node that closes a cycle too is given up for its depth.
#[test]
fn the_depth_is_the_reason_before_a_cycle() {
    let cx = program(shop);
    let node = shown(Named("Loop"));
    let cut = cx.guard_cut(node, None, &[node], cx.depth_cap + 1);
    assert_eq!(cut.expect("a stop").end, WalkEnd::GivenUp);
}

// Property: a cut below one requirement leaves the causes of the others, in the order of the
//   requirements, and marks the whole walk as cut short.
#[test]
fn a_cut_leaves_the_causes_beside_it() {
    let (name, size) = ("HasField<name> of App", "HasField<size> of App");
    let cases = [
        (Pair("Named", "Spare"), vec![name, size], false),
        (Pair("Spare", "Named"), vec![size, name], false),
        (Pair("Loop", "Named"), vec![name], true),
        (Pair("Named", "Grow"), vec![name], true),
    ];
    for (ty, expected, cut) in cases {
        let cx = program(shop);
        let result = walk(&cx, shown(ty));
        assert_eq!(causes(&result), expected, "{ty:?}");
        assert_eq!(result.end != WalkEnd::Complete, cut, "{ty:?}");
        assert_eq!(is_kept(&cx, shown(ty), APP), !cut, "{ty:?}");
    }
}

// Property: what the provider of a growing lookup lacks is reported once, by the route from the
//   first step, whether it is a trait or an associated type. A cause of a larger type only repeats
//   the one of the first type, and is left out. Without growth, each route to a cause stays.
#[test]
fn a_growing_lookup_reports_what_it_lacks_once() {
    let impls: Impls = |node| match (node.trait_name, node.ty, node.args) {
        ("Shower", Named("ShowAll"), [_, Some(Nested(depth))]) => {
            let named = bound("IsNamed", Nested(depth), &[]);
            Some(vec![
                shown(Nested(depth + 1)),
                bound("HasName", APP, &[]),
                named,
            ])
        }
        _ => shop(node),
    };
    let steps = |depth| bound("Shower", Named("ShowAll"), &[APP, Nested(depth)]);
    let cx = TestFactCx {
        mismatches: (0..20)
            .map(|depth| (steps(depth), bound("HasUnit", APP, &[])))
            .collect(),
        ..program(impls)
    };
    let result = walk(&cx, shown(Nested(0)));
    let above = ["CanShow<Grow> of App", "Shower<App, Grow> of ShowAll"];
    let name = [
        above[0],
        above[1],
        "HasName of App",
        "HasField<name> of App",
    ];
    let named = [above[0], above[1], "IsNamed of Grow"];
    let unit = [above[0], above[1], "HasUnit of App is no u8"];
    assert_eq!(
        paths(&result),
        [name.to_vec(), named.to_vec(), unit.to_vec()]
    );
    assert_eq!(result.end, WalkEnd::Cut(growing("Grow", "Grow<Grow>")));
    let twice = walk(&program(shop), shown(Pair("Named", "Other")));
    assert_eq!(causes(&twice), ["HasField<name> of App"; 2]);
}

// Property: of two branches that are cut, a lookup that leads back to itself is the reason before
//   one that grows, and the first is the reason among two of one kind. Whichever is the reason, the
//   first lookup that grows is named beside it, and none where none does.
#[test]
fn a_cycle_is_the_reason_before_a_growing_lookup() {
    // One provider shows the pair too, so its loop starts there, and the first type is a larger
    // one.
    let (grow, swell) = (Some("CanShow<Grow>"), Some("CanShow<Swell>"));
    let cases = [
        (Pair("Loop", "Grow"), cycle("Loop"), grow),
        (Pair("Grow", "Loop"), cycle("Loop"), grow),
        (Pair("Loop", "Turn"), cycle("Loop"), None),
        (Pair("Turn", "Loop"), cycle("Turn"), None),
        (
            Pair("Grow", "Swell"),
            growing("Pair<Grow, Swell>", "Grow"),
            grow,
        ),
        (
            Pair("Swell", "Grow"),
            growing("Pair<Swell, Grow>", "Swell"),
            swell,
        ),
    ];
    for (ty, cut, larger) in cases {
        let result = walk(&program(shop), shown(ty));
        assert_eq!(result.end, WalkEnd::Cut(cut), "{ty:?}");
        assert_eq!(result.growing.as_deref(), larger, "{ty:?}");
    }
}

// Property: every node between the seed and a cause is kept, apart from the obligation that is the
//   cause. Beside a cut, a complete part is kept.
#[test]
fn the_complete_nodes_that_are_no_leaf_are_kept() {
    let cx = program(shop);
    let result = walk(&cx, shown(Pair("Loop", "Named")));
    assert!(matches!(result.end, WalkEnd::Cut(_)));
    let named = Named("Named");
    let has_name = bound("HasName", APP, &[]);
    let provider = bound("Shower", Named("ShowAll"), &[APP, named]);
    for node in [
        shown(named),
        bound("Shower", APP, &[APP, named]),
        provider,
        has_name,
    ] {
        assert!(is_kept(&cx, node, APP), "{node:?}");
    }
    let cut = [shown(Pair("Loop", "Named")), shown(Named("Loop"))];
    for node in [cut[0], cut[1], field("name")] {
        assert!(!is_kept(&cx, node, APP), "{node:?}");
    }
    assert!(!is_kept(&cx, shown(named), named), "another context");
}

// Property: a kept result is used again exactly where no obligation above it is one that it went
//   through, the node and its cause among them, whatever the lifetimes of the one above are.
#[test]
fn a_kept_result_is_used_below_unrelated_obligations() {
    let cx = program(shop);
    let node = shown(Named("Named"));
    let kept = paths(&walk(&cx, node));
    let used = |above: &[TestBound]| {
        let found = cx.reusable_cached(&(node, APP), above);
        found.map(|found| paths(&found))
    };
    let other = shown(Named("Spare"));
    assert_eq!(used(&[]), Some(kept.clone()));
    assert_eq!(used(&[other]), Some(kept));
    for inside in [node, bound("HasName", APP, &[]), field("name")] {
        for lifetime in [0, 1] {
            let inside = TestBound { lifetime, ..inside };
            assert_eq!(used(&[other, inside]), None, "{inside:?}");
        }
    }
}

// Property: the walk takes a kept result in place of a node's own, below the seed too, except
//   below an obligation that the kept result went through.
#[test]
fn a_kept_result_stands_in_for_the_walk() {
    let cx = program(shop);
    let has_name = bound("HasName", APP, &[]);
    let inside = shown(Named("Held"));
    let path = vec![ChainNode::<TestFactCx>::Leaf("kept".to_owned())];
    let result =
        SubResult::<TestFactCx>::cause(path, "kept".to_owned(), "HasField", &[has_name, inside]);
    cx.keep_node((has_name, APP), result);
    assert_eq!(causes(&walk(&cx, has_name)), ["kept"]);
    assert_eq!(causes(&walk(&cx, shown(Named("Named")))), ["kept"]);
    let elsewhere = cx.resolve_node(
        shown(Named("Named")),
        None,
        APP,
        &[inside],
        1,
        &mut KnownLoops::default(),
    );
    assert_eq!(causes(&elsewhere), ["HasField<name> of App"]);
}

// Property: a requirement on a type that another error spoiled ends its branch without a cause and
//   without a cut, and it is not kept. The causes beside it stay.
#[test]
fn a_type_error_ends_its_branch() {
    let cx = program(|node| match node.trait_name {
        "HasBoth" => Some(vec![
            bound("HasName", Error, &[]),
            bound("HasName", APP, &[]),
        ]),
        _ => shop(node),
    });
    let seed = bound("HasBoth", APP, &[]);
    let result = walk(&cx, seed);
    assert_eq!(causes(&result), ["HasField<name> of App"]);
    assert_eq!(result.end, WalkEnd::Complete);
    assert!(is_kept(&cx, seed, APP));
    assert!(!is_kept(&cx, bound("HasName", Error, &[]), APP));
}

// Concern: a node is kept, and the second walk takes it in place of its branch. Without the note on
//   the unresolved type, an overflow would be explained at the first use alone.
// Handled: the note is a part of the result that is kept.
// Property: a walk says that it ended at an unresolved type exactly when a branch of it did,
//   however deep, beside which branch, and in which order, whether the walk went there or took a
//   kept result.
#[test]
fn an_unresolved_type_is_known_at_the_seed() {
    let spoiled = bound("HasName", Error, &[]);
    let (sound, held) = (bound("HasName", APP, &[]), shown(Named("Held")));
    let cx = program(|node| match node.trait_name {
        "HasDeep" => Some(vec![bound("HasSpoiled", APP, &[])]),
        "HasSpoiled" => Some(vec![bound("HasName", Error, &[])]),
        "HasFirst" => Some(vec![bound("HasDeep", APP, &[]), bound("HasName", APP, &[])]),
        "HasLast" => Some(vec![bound("HasName", APP, &[]), bound("HasDeep", APP, &[])]),
        _ => shop(node),
    });
    assert!(walk(&cx, spoiled).unresolved);
    let deep = bound("HasDeep", APP, &[]);
    assert!(walk(&cx, deep).unresolved, "through its branch");
    assert!(is_kept(&cx, deep, APP));
    assert!(walk(&cx, deep).unresolved, "from the kept node");
    for trait_name in ["HasFirst", "HasLast"] {
        let both = walk(&cx, bound(trait_name, APP, &[]));
        assert!(both.unresolved, "{trait_name}");
        assert_eq!(causes(&both), ["HasField<name> of App"], "{trait_name}");
    }
    for node in [sound, held] {
        assert!(!walk(&cx, node).unresolved, "{node:?}");
    }
}
