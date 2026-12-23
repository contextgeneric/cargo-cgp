//! The recovered root cause(s) of a check failure, in owned rustc-free form.
//!
//! The driver's typed resolver builds these from live compiler state and hands them to the
//! [wording](super::wording) and [plan](super::plan) here; keeping the model rustc-free
//! lets the whole diagnosis-to-text layer be unit-tested without a `TyCtxt`.

use std::ops::Deref;

use crate::diagnosis::leaf::{Leaf, NotAProvider};
use crate::diagnosis::node::{ChainNode, DepNode, PartialValue, Subject};

/// One recovered root cause: the leaf it names for the note heading, and every root→leaf path that
/// reaches it. A leaf reached one way has a single path, the common case; a leaf reached through a
/// shared trait several providers depend on has several, which the
/// [dependency graph](crate::DependencyGraph) merges when it renders. Keeping several paths on one
/// cause preserves the *one cause per distinct leaf* invariant the de-duplication signatures, the
/// consumer coalescing, and the derive `help`s all rely on. For a coalesced underived-field cause
/// the heading `leaf` is the merged [`Leaf::UnderivedFields`], while the paths still terminate at
/// the individual per-field leaves so the graph branches to each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cause {
    /// The leaf the note heading names (its lead, code, and derive `help` come from this).
    pub leaf: Leaf,
    /// Every root→leaf path that reaches this cause, each a full chain of nodes (interior hops then
    /// the terminal leaf node).
    pub paths: Vec<Vec<ChainNode>>,
}

/// The root causes of one failure.
///
/// Invariant: one [`Cause`] per distinct leaf, each holding every path that reaches it; every
/// constructor normalizes and the field is private. Reads go through [`Deref`] to `[Cause]`.
///
/// See `cgp-knowledge-base/cargo-cgp/implementation/dependency-graph-rendering.md`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Causes(Vec<Cause>);

impl Causes {
    /// Collect `(leaf, path)` sub-chains, one per way the walk reached a root cause, grouping the
    /// paths that reach one leaf onto a single cause. The walk's own result folds through
    /// this, which keeps a shared trait's diamond intact: a leaf reached twice keeps both
    /// routes rather than only the first.
    pub fn from_sub_chains(chains: impl IntoIterator<Item = (Leaf, Vec<ChainNode>)>) -> Self {
        let mut causes = Causes::default();
        for (leaf, path) in chains {
            causes.add(leaf, path);
        }
        causes
    }

    /// Merge several failures' causes into one set: the emitter's coalesced block, and any anchor
    /// that collects a walk per wired component. Total and associative, which a
    /// concatenation followed by a separate merge would not be.
    pub fn union(parts: impl IntoIterator<Item = Self>) -> Self {
        let mut merged = Causes::default();
        for part in parts {
            for cause in part.0 {
                merged.add_cause(cause);
            }
        }
        merged
    }

    /// Leave out the builder step whose method is `step` from each unset field's step `help`, as
    /// [`Leaf::without_step`] does for one leaf.
    pub fn without_step(&mut self, step: &str) {
        for cause in &mut self.0 {
            cause.leaf.without_step(step);
        }
    }

    /// Head every path with `node`, so a recovered CGP chain hangs beneath the trait the programmer
    /// actually wrote (the wrapper an `impl` block names). Prepending a single constant hop cannot
    /// change any leaf's identity, so the grouping is unaffected and the operation needs no
    /// re-merge.
    pub fn headed_by(&self, node: &DepNode) -> Self {
        Causes(
            self.0
                .iter()
                .map(|cause| Cause {
                    leaf: cause.leaf.clone(),
                    paths: cause
                        .paths
                        .iter()
                        .map(|path| {
                            let mut path = path.clone();
                            path.insert(0, ChainNode::Hop(node.clone()));
                            path
                        })
                        .collect(),
                })
                .collect(),
        )
    }

    /// File one `(leaf, path)` sub-chain under its leaf.
    fn add(&mut self, leaf: Leaf, mut path: Vec<ChainNode>) {
        reword_unimplemented_provider_hop(&mut path);
        self.add_cause(Cause {
            leaf,
            paths: vec![path],
        });
    }

    /// Fold `cause` in, extending the entry for its leaf rather than adding a second one: the
    /// single place the invariant is maintained, which is why every constructor routes through
    /// here. An exact duplicate path is dropped: the [dependency graph](crate::DependencyGraph)
    /// merges paths by structural identity when it renders, so keeping it would change nothing but
    /// the work.
    fn add_cause(&mut self, cause: Cause) {
        match self.0.iter_mut().find(|seen| seen.leaf == cause.leaf) {
            Some(existing) => {
                existing.leaf.reconcile_fix(&cause.leaf);
                for path in cause.paths {
                    if !existing.paths.contains(&path) {
                        existing.paths.push(path);
                    }
                }
            }
            None => self.0.push(cause),
        }
    }
}

impl FromIterator<Cause> for Causes {
    /// Collect ready-made causes, folding any that name one leaf together, so collecting cannot
    /// produce a `Causes` that breaks the invariant either.
    fn from_iter<I: IntoIterator<Item = Cause>>(iter: I) -> Self {
        let mut causes = Causes::default();
        for cause in iter {
            causes.add_cause(cause);
        }
        causes
    }
}

impl Deref for Causes {
    type Target = [Cause];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

/// What the failing trait is, chosen by the anchor that matched the caret. It selects a block's
/// class code and how its class sentence names the trait.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolvedClass {
    /// A `#[check_providers]` entry, or a provider's own method called directly (`CGP-E002`). It
    /// holds the provider, and [`Resolved::consumers`] the provider trait it fails to implement for
    /// [`Resolved::context`].
    Provider(String),
    /// A call to one of CGP's extensible-data traits, a cast such as `CanUpcast`, a builder
    /// operation such as `BuildField`, or an extractor operation (`CGP-E050`). It is worded with
    /// the plain trait sentence, since these traits are not components.
    DataOperation,
    /// A call to a builder step, initializer, or composite from `#[builder]` or `#[cgp_builder]`,
    /// recognized by its marker supertrait (`CGP-E051`). It holds the partial value that the step
    /// runs on, for the class sentence to name in words. An initializer runs on the context type
    /// itself, so it holds `None`.
    BuilderStep(Option<PartialValue>),
    /// A CGP consumer trait, from a `check_components!` entry or a consumer-method call
    /// (`CGP-E001`).
    Consumer,
    /// Any other trait: a hand-written wrapper such as `CanHandleApiSend`, or a `#[cgp_fn]` blanket
    /// trait (`CGP-E003`).
    Wrapper,
}

/// The recovered root cause(s) of a check failure, in owned form so they outlive the inference
/// contexts they were read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    /// The type the failing trait(s) are (not) implemented for: the header subject. Usually the
    /// checked context itself (`Rectangle`), but for a wrapper implemented on a *foreign* type that
    /// merely holds the context (`Router<Arc<MockApp>>`), it is that foreign type, and
    /// [`subject_is_context`](Resolved::subject_is_context) is then `false`.
    pub context: String,
    /// The trait(s) the context fails to implement, with a generic component's extra parameters
    /// reattached (e.g. `CanCalculateArea<f64>`), one per failing component, in first-seen order.
    /// The emitter words a rewritten main message around these.
    pub consumers: Vec<String>,
    /// What the failing trait is, which selects the block's class.
    pub class: ResolvedClass,
    /// Whether [`context`](Resolved::context) is the checked CGP context itself (`true`, the usual
    /// case) or a foreign wrapper type the failing trait is implemented for that merely holds the
    /// context (`false`), as `Router<Arc<MockApp>>` does for a routing trait. It selects whether
    /// the header calls the subject a `context` or names it plainly, so a foreign wrapper is not
    /// mislabelled a context.
    pub subject_is_context: bool,
    /// The root causes, one entry per distinct leaf, in first-seen order.
    pub causes: Causes,
}

/// Reword the provider-trait hop directly above a [`Leaf::NotAProvider`] of the same provider. The
/// hop reads as a step through the provider's impl of the trait, which the leaf beneath says does
/// not exist, so it becomes the requirement it is ([`DepNode::ProviderRequired`]). It stays a step
/// of the chain with every fact it carried. A hop whose context is a partial value stays as it is.
fn reword_unimplemented_provider_hop(path: &mut [ChainNode]) {
    let [
        ..,
        ChainNode::Hop(hop),
        ChainNode::Leaf(Leaf::NotAProvider(NotAProvider {
            provider: leaf_provider,
            ..
        })),
    ] = path
    else {
        return;
    };
    if let DepNode::Provider {
        trait_ref,
        subject: Subject::Type(context),
        provider,
    } = hop
        && provider == leaf_provider
    {
        *hop = DepNode::ProviderRequired {
            trait_ref: std::mem::take(trait_ref),
            context: std::mem::take(context),
            provider: std::mem::take(provider),
        };
    }
}
