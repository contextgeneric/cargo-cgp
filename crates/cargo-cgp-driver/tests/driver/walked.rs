//! What the walk finds below an obligation, for the tests of its rules.

use cargo_cgp_cause::{CanDescribeCause as _, ChainNode, DepNode};
use cargo_cgp_driver::resolve::RustcCx;
use cargo_cgp_driver::resolve::cache::RustcWalkTypes;
use cargo_cgp_leaf::RealLeaf;
use cargo_cgp_rustc_walk::NodeKey;
use cargo_cgp_walk::{CanWalk as _, SubResult};
use cargo_cgp_wiring_overflow::WiringOverflow;
use rustc_middle::ty::print::with_forced_trimmed_paths;
use rustc_middle::ty::{self, Ty, TyCtxt, Upcast as _};

use crate::driver::causes::obligation;
use crate::driver::leaf_cx::LeafCx;
use crate::driver::subject::with_subject;

/// The result of a walk from one obligation.
#[derive(Debug, PartialEq, Eq)]
pub struct Walked {
    /// Each path to a cause: its hops, then the sentence that states the cause.
    pub paths: Vec<Vec<String>>,
    /// Why a guard cut the walk.
    pub cut: Option<WiringOverflow>,
    /// Whether the result is marked as cut short.
    pub incomplete: bool,
    /// Whether the cache holds the result.
    pub cached: bool,
}

/// The obligation that the first of `types` implements the trait `name` for the others, as the walk
/// takes it.
pub fn clause<'tcx>(
    cx: RustcCx<'_, 'tcx>,
    name: &str,
    types: &[Ty<'tcx>],
) -> ty::PolyTraitClause<'tcx> {
    ty::Binder::dummy(obligation(cx, name, types)).upcast(cx.tcx)
}

/// Whether the cache holds the result of `obligation` below `context`.
pub fn is_cached<'tcx>(
    cx: RustcCx<'_, 'tcx>,
    obligation: ty::PolyTraitClause<'tcx>,
    context: Ty<'tcx>,
) -> bool {
    let key = NodeKey::new(cx.tcx, obligation, context);
    cx.cache.get(&key).is_some()
}

/// A hop in few words: a consumer trait or an ordinary one with its type, a provider, a path, or a
/// variant with the method that is dispatched to it.
pub fn hop_words(hop: &DepNode) -> String {
    match hop {
        DepNode::Consumer {
            trait_ref, subject, ..
        } => format!("{trait_ref} for {}", subject.describe()),
        DepNode::Provider { provider, .. } | DepNode::ProviderRequired { provider, .. } => {
            provider.clone()
        }
        DepNode::Redirect { path, .. } => path.clone(),
        DepNode::Trait { trait_ref, subject } => {
            format!("{trait_ref} of {}", subject.describe())
        }
        DepNode::Dispatch { method, variant } => format!("{method} to {variant}"),
    }
}

/// The paths of `result` to its causes.
pub fn paths(result: &SubResult<RustcWalkTypes>) -> Vec<Vec<String>> {
    let words = |node: &ChainNode<RealLeaf>| match node {
        ChainNode::<RealLeaf>::Hop(hop) => hop_words(hop),
        ChainNode::<RealLeaf>::Leaf(leaf) => LeafCx.describe_cause(leaf),
    };
    let causes = result.causes.iter();
    causes
        .map(|cause| cause.path.iter().map(words).collect())
        .collect()
}

/// Walk from the obligation that the first of `types` implements the trait `name` for the others,
/// over the program `items`, with that first type as the context.
pub fn walk(items: &str, name: &str, types: &str) -> Walked {
    let mut walked = None;
    with_subject(items, &format!("Subject = ({types},)"), |cx, tuple, _| {
        let types = tuple.tuple_fields();
        let seed = clause(cx, name, types);
        let context = types[0];
        let found = with_forced_trimmed_paths!(cx.resolve_node(seed, None, context, &[], 0));
        walked = Some(Walked {
            paths: paths(&found),
            cut: found.cut,
            incomplete: found.incomplete,
            cached: is_cached(cx, seed, context),
        });
    });
    walked.expect("the walk ran")
}

/// A type that a call leaves open, as the walk carries it.
pub fn unknown(tcx: TyCtxt<'_>) -> Ty<'_> {
    let bound = ty::PlaceholderType::new_anon(ty::UniverseIndex::ROOT, ty::BoundVar::from_u32(0));
    Ty::new_placeholder(tcx, bound)
}

/// The tuple of `types`, which are separated by commas, as a source writes it.
pub fn tuple_of(types: &str) -> String {
    if types.is_empty() {
        "()".to_owned()
    } else {
        format!("({types},)")
    }
}
