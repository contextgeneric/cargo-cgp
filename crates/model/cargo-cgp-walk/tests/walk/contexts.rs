//! The context that a node is about, and which requirements belong to it.

use cargo_cgp_walk::{CanJudgeObligation as _, CanKeepNode as _, CanWalk as _};

use crate::walk::fact_cx::TestTy::{Builder, Named};
use crate::walk::fact_cx::{TestBound, TestTy, bound, program};
use crate::walk::shop::{APP, paths, walk};

const INNER: TestTy = Named("Inner");
const EMPTY: TestTy = Builder("Inner");
const U8: TestTy = Named("u8");

// Property: a consumer trait on another type that can be a context is about that type, and so is
//   the provider trait of the type that a partial value builds, for that value. Anything else is
//   about the context above it.
#[test]
fn a_consumer_trait_is_about_its_own_context() {
    let show_all = Named("ShowAll");
    let cases = [
        (APP, bound("CanGreet", APP, &[]), APP),
        (APP, bound("CanGreet", INNER, &[]), INNER),
        (APP, bound("CanGreet", U8, &[]), APP),
        (APP, bound("HasName", INNER, &[]), APP),
        (APP, bound("Greeter", INNER, &[APP]), APP),
        (EMPTY, bound("Greeter", INNER, &[EMPTY]), INNER),
        (EMPTY, bound("Greeter", show_all, &[EMPTY]), EMPTY),
        (EMPTY, bound("Greeter", INNER, &[INNER]), EMPTY),
        (EMPTY, bound("HasName", INNER, &[EMPTY]), EMPTY),
        (APP, bound("Greeter", INNER, &[EMPTY]), APP),
    ];
    let cx = program(|_| None);
    for (above, node, about) in cases {
        assert_eq!(cx.rooted_context(node, above), about, "{node:?}");
    }
}

// Property: the walk follows a consumer trait on another context for that one. The provider of its
//   entry is then routing, which has no hop, and the result is kept for that context alone, where
//   a walk that starts there finds it.
#[test]
fn a_consumer_trait_is_followed_for_its_own_context() {
    let on_inner = bound("CanShow", INNER, &[U8]);
    let cx = program(|node| match (node.trait_name, node.ty) {
        ("HasPartner", APP) => Some(vec![bound("CanShow", INNER, &[U8])]),
        ("CanShow", INNER) => Some(vec![bound("Shower", INNER, &[INNER, U8])]),
        ("Shower", INNER) => Some(vec![bound("DelegateComponent", INNER, &[U8])]),
        _ => None,
    });
    let path = [
        "HasPartner of App",
        "CanShow<u8> of Inner",
        "DelegateComponent<u8> of Inner",
    ];
    assert_eq!(paths(&walk(&cx, bound("HasPartner", APP, &[]))), [path]);
    let kept = cx.kept_node(&(on_inner, INNER)).expect("a kept result");
    assert_eq!(paths(&kept), [&path[1..]]);
    assert!(cx.kept_node(&(on_inner, APP)).is_none());
}

/// The requirements that the walk reads, with what it makes of each: whether it belongs to the
/// context, whether the walk goes into it, and whether it belongs to another context.
fn readings() -> [(TestBound, (bool, bool, bool)); 10] {
    let show_all = Named("ShowAll");
    [
        (bound("CanGreet", APP, &[]), (true, true, false)),
        (bound("HasName", APP, &[]), (true, true, false)),
        (bound("CanGreet", INNER, &[]), (false, false, false)),
        (bound("Greeter", show_all, &[APP]), (true, true, false)),
        (bound("Greeter", show_all, &[INNER]), (true, true, true)),
        (
            bound("DelegateComponent", INNER, &[APP]),
            (true, true, false),
        ),
        (bound("HasBuilder", INNER, &[]), (false, true, false)),
        (bound("AreaWalk", INNER, &[]), (false, true, false)),
        (bound("Clone", INNER, &[INNER]), (false, false, false)),
        (bound("HasField", INNER, &[]), (false, true, false)),
    ]
}

// Property: a requirement on the context, one on any provider, and a look-up in a table belong to
//   the context. The walk also goes into a data operation and a dispatch walk, and into nothing
//   else. A provider for another context is told apart.
#[test]
fn a_requirement_belongs_to_the_context_or_not() {
    let cx = program(|_| None);
    for (node, expected) in readings() {
        let found = (
            cx.is_context_side(node, APP),
            cx.is_descendable(node, APP),
            cx.is_other_context_provider(node, APP),
        );
        assert_eq!(found, expected, "{node:?}");
    }
}

// Property: the two checks of a provider are dropped, and no other requirement is.
#[test]
fn only_the_checks_of_a_provider_are_dropped() {
    let cx = program(|_| None);
    for name in ["IsProviderFor", "CanUseComponent"] {
        assert!(cx.is_workaround_plumbing(bound(name, APP, &[])), "{name}");
    }
    for (node, _) in readings() {
        assert!(!cx.is_workaround_plumbing(node), "{node:?}");
    }
}
