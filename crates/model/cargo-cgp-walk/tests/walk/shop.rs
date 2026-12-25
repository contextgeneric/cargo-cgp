//! A program whose context shows each type by a provider, and what a walk of it finds.

use cargo_cgp_cause::{ChainNode, DepNode};
use cargo_cgp_walk::{CanWalk as _, SubResult};
use cargo_cgp_wiring_overflow::{OverflowStep, WiringOverflow};

use crate::walk::fact_cx::TestTy::{Named, Nested, Pair};
use crate::walk::fact_cx::{TestBound, TestFactCx, TestTy, bound};

/// The context of the program.
pub const APP: TestTy = Named("App");

/// The obligation that `App` shows `ty`.
pub fn shown(ty: TestTy) -> TestBound {
    bound("CanShow", APP, &[ty])
}

/// The obligation on the field `name` of `App`.
pub fn field(name: &'static str) -> TestBound {
    bound("HasField", APP, &[Named(name)])
}

/// The type of the program that is called `name`.
fn ty(name: &'static str) -> TestTy {
    if name == "Grow" {
        Nested(0)
    } else {
        Named(name)
    }
}

/// What the provider `ShowAll` needs to show `ty` on `App`: a `Loop` or a `Turn` itself again, a
/// `Grow` or a `Swell` a larger one, a `Held` nothing, a pair both of its types, and any other
/// type a trait of `App`.
fn needs(ty_shown: TestTy) -> Vec<TestBound> {
    match ty_shown {
        Named("Loop" | "Turn") => vec![shown(ty_shown)],
        Named("Held") => Vec::new(),
        Named("Spare") => vec![bound("HasSize", APP, &[])],
        Named("Swell") => vec![shown(Nested(1))],
        Nested(depth) => vec![shown(Nested(depth + 1))],
        Pair(first, second) => vec![shown(ty(first)), shown(ty(second))],
        _ => vec![bound("HasName", APP, &[])],
    }
}

/// The impls of the program: `CanShow` of `App` routes to `App` as a provider, whose entry is
/// `ShowAll`, and a trait of a field is there for a type that has the field.
pub fn shop(node: TestBound) -> Option<Vec<TestBound>> {
    match (node.trait_name, node.ty, node.args) {
        ("CanShow", APP, [Some(ty), _]) => Some(vec![bound("Shower", APP, &[APP, ty])]),
        ("Shower", APP, [_, Some(ty)]) => Some(vec![bound("Shower", Named("ShowAll"), &[APP, ty])]),
        ("Shower", Named("ShowAll"), [_, Some(ty)]) => Some(needs(ty)),
        ("HasName", APP, _) => Some(vec![field("name")]),
        ("HasSize", APP, _) => Some(vec![field("size")]),
        _ => None,
    }
}

/// The step in which `ShowAll` shows `ty` by requiring that `App` shows `required`.
pub fn step(ty: &str, required: &str) -> OverflowStep {
    OverflowStep {
        provider: "ShowAll".to_owned(),
        provider_trait: format!("Shower<{ty}>"),
        context: "App".to_owned(),
        requires: format!("CanShow<{required}>"),
        required_of: "App".to_owned(),
    }
}

/// The cut of a lookup that comes back to `ty`.
pub fn cycle(ty: &str) -> WiringOverflow {
    WiringOverflow::Cycle {
        closing: Some(step(ty, ty)),
    }
}

/// The result of the walk from `node` for `App`.
pub fn walk(cx: &TestFactCx, node: TestBound) -> SubResult<TestFactCx> {
    cx.resolve_node(node, None, APP, &[], 0)
}

/// Each path of `result`: its hops, and the leaf at its end.
pub fn paths(result: &SubResult<TestFactCx>) -> Vec<Vec<String>> {
    let words = |node: &ChainNode<TestFactCx>| match node {
        ChainNode::<TestFactCx>::Hop(DepNode::Trait { trait_ref, subject }) => {
            format!("{trait_ref} of {}", subject.describe().replace('`', ""))
        }
        ChainNode::<TestFactCx>::Hop(DepNode::Dispatch { method, variant }) => {
            format!("{method} to {variant}")
        }
        ChainNode::<TestFactCx>::Hop(hop) => panic!("no label of a test reads as {hop:?}"),
        ChainNode::<TestFactCx>::Leaf(leaf) => leaf.clone(),
    };
    let causes = result.causes.iter();
    causes
        .map(|cause| cause.path.iter().map(words).collect())
        .collect()
}

/// The leaf of each cause of `result`.
pub fn causes(result: &SubResult<TestFactCx>) -> Vec<&str> {
    let causes = result.causes.iter();
    causes.map(|cause| cause.leaf.as_str()).collect()
}
