//! The guards of the walk, and what it keeps in the cache.

use cargo_cgp_driver::resolve::RustcCx;
use cargo_cgp_driver::resolve::cache::NodeKey;
use cargo_cgp_driver::resolve::walk::{
    MAX_DEPTH, guard_cut, is_has_field, resolve_node, reusable_cached,
};
use cargo_cgp_facts::CanReadImplObligations as _;
use cargo_cgp_wiring_overflow::{OverflowStep, WiringOverflow};
use rustc_middle::ty::{self, Ty};

use crate::driver::subject::with_subject;
use crate::driver::walked::{clause, is_cached, paths, walk};

/// `App` shows each type by an entry of its own. A `Loop` needs itself again, a `Grow` needs a
/// larger type, and a `Named` or a `Spare` needs a field that `App` lacks. A `Pair` needs both of
/// its types, and a `Lent` needs itself with another lifetime.
const LOOPS: &str = "\
    #[cgp_component(Shower)]\n\
    pub trait CanShow<T> { fn show(&self); }\n\
    #[cgp_auto_getter]\n\
    pub trait HasName { fn name(&self) -> &str; }\n\
    #[cgp_auto_getter]\n\
    pub trait HasSize { fn size(&self) -> &u64; }\n\
    pub struct Loop;\n\
    pub struct Turn;\n\
    pub struct Grow<T>(pub T);\n\
    pub struct Named;\n\
    pub struct Spare;\n\
    pub struct Pair<A, B>(pub A, pub B);\n\
    pub struct Lent<'a>(pub &'a u8);\n\
    #[cgp_impl(new ShowLoop)]\n\
    #[uses(CanShow<Loop>)]\n\
    impl Shower<Loop> { fn show(&self) {} }\n\
    #[cgp_impl(new ShowTurn)]\n\
    #[uses(CanShow<Turn>)]\n\
    impl Shower<Turn> { fn show(&self) {} }\n\
    #[cgp_impl(new ShowGrow)]\n\
    #[uses(CanShow<Grow<Grow<T>>>)]\n\
    impl<T> Shower<Grow<T>> { fn show(&self) {} }\n\
    #[cgp_impl(new ShowNamed)]\n\
    #[uses(HasName)]\n\
    impl Shower<Named> { fn show(&self) {} }\n\
    #[cgp_impl(new ShowSpare)]\n\
    #[uses(HasSize)]\n\
    impl Shower<Spare> { fn show(&self) {} }\n\
    #[cgp_impl(new ShowLent)]\n\
    #[uses(CanShow<Lent<'static>>)]\n\
    impl<'a> Shower<Lent<'a>> { fn show(&self) {} }\n\
    #[cgp_impl(new ShowPair)]\n\
    #[uses(CanShow<A>, CanShow<B>)]\n\
    impl<A, B> Shower<Pair<A, B>> { fn show(&self) {} }\n\
    #[derive(HasField)]\n\
    pub struct App {}\n\
    delegate_components! {\n\
        App {\n\
            open ShowerComponent;\n\
            @ShowerComponent.Loop: ShowLoop,\n\
            @ShowerComponent.Turn: ShowTurn,\n\
            @ShowerComponent.<T> Grow<T>: ShowGrow,\n\
            @ShowerComponent.Named: ShowNamed,\n\
            @ShowerComponent.Spare: ShowSpare,\n\
            @ShowerComponent.<A, B> Pair<A, B>: ShowPair,\n\
            @ShowerComponent.<'a> Lent<'a>: ShowLent,\n\
        }\n\
    }";

/// The step in which `provider` shows `shown` by requiring that `App` shows `required`.
fn step(provider: &str, shown: &str, required: &str) -> OverflowStep {
    OverflowStep {
        provider: provider.to_owned(),
        provider_trait: format!("Shower<{shown}>"),
        context: "App".to_owned(),
        requires: format!("CanShow<{required}>"),
        required_of: "App".to_owned(),
    }
}

/// The cut of a lookup that `provider` closes on `shown`.
fn cycle(provider: &str, shown: &str) -> WiringOverflow {
    WiringOverflow::Cycle {
        closing: Some(step(provider, shown, shown)),
    }
}

/// The cut of a lookup that grows, and whose first other requirement is `CanShow<next>`, which
/// `provider` has for `CanShow<shown>`.
fn growing(provider: &str, shown: &str, next: &str) -> WiringOverflow {
    WiringOverflow::Growing {
        larger: Some(format!("CanShow<{next}>")),
        growing: Some(step(provider, shown, next)),
    }
}

// Property: a walk that either guard cuts finds no cause on that branch, says why it was cut, is
//   marked as cut short, and is not kept.
#[test]
fn a_cut_walk_is_marked_and_not_kept() {
    let cases = [
        ("App, Loop", cycle("ShowLoop", "Loop")),
        (
            "App, Grow<u8>",
            growing("ShowGrow", "Grow<u8>", "Grow<Grow<u8>>"),
        ),
        ("App, Lent<'static>", cycle("ShowLent", "Lent<'_>")),
    ];
    for (types, cut) in cases {
        let walked = walk(LOOPS, "CanShow", types);
        assert_eq!(walked.cut, Some(cut), "{types}");
        assert_eq!(walked.paths, Vec::<Vec<String>>::new(), "{types}");
        assert!(walked.incomplete && !walked.cached, "{types}: {walked:?}");
    }
}

// Property: a walk without a cut is complete, and it is kept.
#[test]
fn a_walk_to_its_causes_is_kept() {
    let walked = walk(LOOPS, "CanShow", "App, Named");
    let path = [
        "CanShow<Named> for `App`",
        "PathCons<ShowerComponent, Nil>",
        "ShowNamed",
        "HasName of `App`",
        "missing field `name` on `App`",
    ];
    assert_eq!(walked.paths, [path]);
    assert_eq!(walked.cut, None);
    assert!(!walked.incomplete && walked.cached, "{walked:?}");
}

// Property: a cut below one requirement leaves the causes of the others, in the order that the
//   program wrote the requirements, and marks the whole walk as cut short.
#[test]
fn a_cut_leaves_the_causes_beside_it() {
    let name = "missing field `name` on `App`";
    let size = "missing field `size` on `App`";
    let cases = [
        ("App, Pair<Named, Spare>", vec![name, size], false),
        ("App, Pair<Spare, Named>", vec![size, name], false),
        ("App, Pair<Loop, Named>", vec![name], true),
        ("App, Pair<Named, Grow<u8>>", vec![name], true),
    ];
    for (types, causes, cut) in cases {
        let walked = walk(LOOPS, "CanShow", types);
        let found: Vec<_> = walked.paths.iter().map(|path| path.last()).collect();
        let causes: Vec<_> = causes.iter().map(|cause| cause.to_string()).collect();
        assert_eq!(
            found,
            causes.iter().map(Some).collect::<Vec<_>>(),
            "{types}"
        );
        assert_eq!(walked.incomplete, cut, "{types}");
        assert_eq!(walked.cached, !cut, "{types}");
    }
}

// Property: of two branches that are cut, a lookup that leads back to itself is the reason before
//   one that grows, and the first is the reason among two of one kind.
#[test]
fn a_cycle_is_the_reason_before_a_growing_lookup() {
    let cases = [
        ("App, Pair<Loop, Grow<u8>>", cycle("ShowLoop", "Loop")),
        ("App, Pair<Grow<u8>, Loop>", cycle("ShowLoop", "Loop")),
        ("App, Pair<Loop, Turn>", cycle("ShowLoop", "Loop")),
        ("App, Pair<Turn, Loop>", cycle("ShowTurn", "Turn")),
        (
            "App, Pair<Grow<u8>, Grow<u16>>",
            growing("ShowPair", "Pair<Grow<u8>, Grow<u16>>", "Grow<u8>"),
        ),
        (
            "App, Pair<Grow<u16>, Grow<u8>>",
            growing("ShowPair", "Pair<Grow<u16>, Grow<u8>>", "Grow<u16>"),
        ),
    ];
    for (types, cut) in cases {
        assert_eq!(walk(LOOPS, "CanShow", types).cut, Some(cut), "{types}");
    }
}

// Property: every node between the seed and a cause is kept, apart from the obligation that is the
//   cause, whose wording can depend on the one above it. Beside a cut, a complete part is kept.
#[test]
fn the_complete_nodes_that_are_no_leaf_are_kept() {
    with_subject(
        LOOPS,
        "Subject = (App, Named, Loop, Pair<Loop, Named>)",
        |cx, tuple, _| {
            let [app, named, looping, pair] = tuple.tuple_fields()[..] else {
                panic!("the alias has four types");
            };
            let seed = clause(cx, "CanShow", &[app, pair]);
            let result = resolve_node(cx, seed, None, app, &[], 0);
            assert!(result.incomplete);
            let kept = |name, types: &[_]| is_cached(cx, clause(cx, name, types), app);
            assert!(!kept("CanShow", &[app, pair]));
            assert!(!kept("CanShow", &[app, looping]));
            assert!(kept("CanShow", &[app, named]));
            assert!(kept("HasName", &[app]));
            assert!(!is_cached(cx, field_bound(cx, app), app));
        },
    );
}

/// The bound on the field that `HasName` needs of `app`.
fn field_bound<'tcx>(cx: RustcCx<'_, 'tcx>, app: Ty<'tcx>) -> ty::PolyTraitClause<'tcx> {
    let bounds = cx.impl_obligations(clause(cx, "HasName", &[app]));
    let mut fields = bounds.expect("an impl").into_iter();
    let field = fields.find(|bound| is_has_field(cx.tcx, *bound));
    field.expect("a bound on a field")
}

// Property: a kept result is used again exactly where no obligation above it is one that it went
//   through, the node and its cause among them. The same obligation below another context has a
//   result of its own.
#[test]
fn a_kept_result_is_used_below_unrelated_obligations() {
    with_subject(LOOPS, "Subject = (App, Named, Spare)", |cx, tuple, _| {
        let [app, named, spare] = tuple.tuple_fields()[..] else {
            panic!("the alias is a triple");
        };
        let node = clause(cx, "CanShow", &[app, named]);
        let kept = resolve_node(cx, node, None, app, &[], 0);
        let key = NodeKey::new(cx.tcx, node, app);
        let used = |above: &[_]| reusable_cached(cx, &key, above).map(|found| paths(&found));
        let other = clause(cx, "CanShow", &[app, spare]);
        assert_eq!(used(&[]), Some(paths(&kept)));
        assert_eq!(used(&[other]), Some(paths(&kept)));
        for inside in [node, clause(cx, "HasName", &[app]), field_bound(cx, app)] {
            assert_eq!(used(&[other, inside]), None, "{inside}");
        }
        assert!(!is_cached(cx, node, named));
    });
}

// Property: a node is cut for its depth only past `MAX_DEPTH`, and there also when no obligation
//   above it grows.
#[test]
fn only_a_node_past_the_cap_is_cut() {
    with_subject(LOOPS, "Subject = (App, Named)", |cx, tuple, _| {
        let node = clause(cx, "CanShow", tuple.tuple_fields());
        assert!(guard_cut(cx.tcx, node, None, &[], MAX_DEPTH).is_none());
        let cut = guard_cut(cx.tcx, node, None, &[], MAX_DEPTH + 1).expect("a cut");
        let reason = WiringOverflow::Growing {
            larger: None,
            growing: None,
        };
        assert_eq!(cut.cut, Some(reason));
        assert!(cut.incomplete);
    });
}
