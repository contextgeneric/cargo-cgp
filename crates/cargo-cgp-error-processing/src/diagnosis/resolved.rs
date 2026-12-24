//! The recovered root cause(s) of a check failure, in owned rustc-free form.
//!
//! The driver's typed resolver builds these from live compiler state and hands them to the
//! [wording](super::wording) and [plan](super::plan) here; keeping the model rustc-free
//! lets the whole diagnosis-to-text layer be unit-tested without a `TyCtxt`.

use std::ops::Deref;

use cargo_cgp_partial::PartialValue;
use cgp::prelude::*;

use crate::diagnosis::cause::{
    CanClearFix, CanOmitStep, CanRecognizeUnimplementedProvider, CanReconcileCause, CauseIdentity,
    HasLeafType,
};
use crate::diagnosis::leaf::RealLeaf;
use crate::diagnosis::node::{__ChainNode, ChainNode, DepNode, HasChainTypes, Subject};

/// The causes of a failure, beside the functions that keep one cause for each distinct leaf.
#[cgp_module(CanMergeCauses)]
#[use_type(HasLeafType.Leaf, HasChainTypes.{open ChainNode})]
#[uses(
    HasLeafType<Leaf: Clone + PartialEq>,
    CauseIdentity,
    CanClearFix<Leaf>,
    CanReconcileCause<Leaf>,
    CanRecognizeUnimplementedProvider<Leaf>
)]
pub mod merge_causes {
    use super::{
        CanClearFix, CanRecognizeUnimplementedProvider, CanReconcileCause, CauseIdentity,
        ChainNode, DepNode, HasChainTypes, HasLeafType, Subject,
    };

    /// One recovered root cause: the leaf it names for the note heading, and every root→leaf path
    /// that reaches it. A leaf reached one way has a single path, the common case; a leaf reached
    /// through a shared trait several providers depend on has several, which the
    /// [dependency graph](crate::DependencyGraph) merges when it renders. Keeping several paths on
    /// one cause preserves the *one cause per distinct leaf* invariant the de-duplication
    /// signatures, the consumer coalescing, and the derive `help`s all rely on. For a coalesced
    /// underived-field cause the heading `leaf` is the merged
    /// [`Leaf::UnderivedFields`](crate::Leaf::UnderivedFields), while the paths still terminate at
    /// the individual per-field leaves so the graph branches to each.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Cause {
        /// The leaf the note heading names (its lead, code, and derive `help` come from this).
        pub leaf: Leaf,
        /// Every root→leaf path that reaches this cause, each a full chain of nodes (interior hops
        /// then the terminal leaf node).
        pub paths: Vec<Vec<ChainNode>>,
    }

    /// The root causes of one failure.
    ///
    /// Invariant: one [`Cause`] per distinct leaf, each holding every path that reaches it, and no
    /// path's last leaf carries a fact for a `help`. Two leaves are distinct when they differ in
    /// more than these facts. Every function that adds a cause goes through `add_cause`, and the
    /// field is hidden outside this file. Reads go through [`Deref`](std::ops::Deref) to `[Cause]`.
    ///
    /// See `cgp-knowledge-base/cargo-cgp/implementation/dependency-graph-rendering.md`.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Causes {
        pub(super) causes: Vec<Cause>,
    }

    /// Collect `(leaf, path)` sub-chains, one per way the walk reached a root cause, grouping the
    /// paths that reach one leaf onto a single cause. The walk's own result folds through
    /// this, which keeps a shared trait's diamond intact: a leaf reached twice keeps both
    /// routes rather than only the first.
    pub fn from_sub_chains(
        &self,
        chains: impl IntoIterator<Item = (Leaf, Vec<ChainNode>)>,
    ) -> Causes {
        let mut causes = Causes { causes: Vec::new() };
        for (leaf, mut path) in chains {
            self.reword_unimplemented_provider_hop(&mut path);
            let paths = Vec::from([path]);
            self.add_cause(&mut causes, Cause { leaf, paths });
        }
        causes
    }

    /// Merge several failures' causes into one set: the emitter's coalesced block, and any anchor
    /// that collects a walk per wired component. Total and associative, which a
    /// concatenation followed by a separate merge would not be.
    pub fn union_causes(&self, parts: impl IntoIterator<Item = Causes>) -> Causes {
        let mut merged = Causes { causes: Vec::new() };
        for part in parts {
            for cause in part.causes {
                self.add_cause(&mut merged, cause);
            }
        }
        merged
    }

    /// Fold `cause` in, extending the entry for its leaf rather than adding a second one: the
    /// single place the invariant is maintained, which is why every way to add a cause routes
    /// through here. Two causes are one when their leaves are equal without the `help` facts, which
    /// the kept leaf then reconciles. The leaf that ends a path is cleared of them, so the
    /// [dependency graph](crate::DependencyGraph), which merges equal nodes, draws one cause once.
    /// An exact duplicate path is dropped, since keeping it would change nothing but the work.
    pub fn add_cause(&self, causes: &mut Causes, cause: Cause) {
        let Cause { leaf, mut paths } = cause;
        for path in &mut paths {
            if let Some(ChainNode::Leaf(end)) = path.last_mut() {
                self.clear_fix(end);
            }
        }
        let identity = self.cause_identity(&leaf);
        let same = |seen: &&mut Cause| self.cause_identity(&seen.leaf) == identity;
        match causes.causes.iter_mut().find(same) {
            Some(existing) => {
                self.reconcile_cause(&mut existing.leaf, leaf);
                for path in paths {
                    if !existing.paths.contains(&path) {
                        existing.paths.push(path);
                    }
                }
            }
            None => causes.causes.push(Cause { leaf, paths }),
        }
    }

    /// Reword the provider-trait hop directly above the cause that the same provider has no impl
    /// of the trait. The hop reads as a step through the provider's impl of the trait, which the
    /// leaf beneath says does not exist, so it becomes the requirement it is
    /// ([`DepNode::ProviderRequired`]). It stays a step of the chain with every fact it carried. A
    /// hop whose context is a partial value stays as it is.
    fn reword_unimplemented_provider_hop(&self, path: &mut [ChainNode]) {
        let [.., ChainNode::Hop(hop), ChainNode::Leaf(leaf)] = path else {
            return;
        };
        if let DepNode::Provider {
            trait_ref,
            subject: Subject::Type(context),
            provider,
        } = hop
            && self.is_unimplemented_provider(leaf, provider)
        {
            *hop = DepNode::ProviderRequired {
                trait_ref: std::mem::take(trait_ref),
                context: std::mem::take(context),
                provider: std::mem::take(provider),
            };
        }
    }
}

// The methods of `Causes`, on the item the module generates for it, since a module takes no impl
// block. None of them adds a cause.
impl<Leaf: Clone> __Causes<Leaf, __ChainNode<Leaf>> {
    /// Head every path with `node`, so a recovered CGP chain hangs beneath the trait the programmer
    /// actually wrote (the wrapper an `impl` block names). Prepending a single constant hop cannot
    /// change any leaf's identity, so the grouping is unaffected and the operation needs no
    /// re-merge.
    pub fn headed_by(&self, node: &DepNode) -> Self {
        let causes = self.causes.iter().map(|cause| __Cause {
            leaf: cause.leaf.clone(),
            paths: cause
                .paths
                .iter()
                .map(|path| {
                    let mut path = path.clone();
                    path.insert(0, __ChainNode::Hop(node.clone()));
                    path
                })
                .collect(),
        });
        Self {
            causes: causes.collect(),
        }
    }
}

impl<Leaf, Node> Default for __Causes<Leaf, Node> {
    /// No causes.
    fn default() -> Self {
        Self { causes: Vec::new() }
    }
}

impl<Leaf, Node> Deref for __Causes<Leaf, Node> {
    type Target = [__Cause<Leaf, Node>];

    fn deref(&self) -> &Self::Target {
        &self.causes
    }
}

/// Leave out the builder step whose method is `step` from the steps that the `help` of each of
/// `causes` names.
#[cgp_fn(CanOmitStepOfCauses)]
#[uses(CanOmitStep<Leaf>)]
#[use_type(HasLeafType.Leaf, CanMergeCauses.{open Causes})]
pub fn omit_step_of_causes(&self, causes: &mut Causes, step: &str) {
    for cause in &mut causes.causes {
        self.omit_step(&mut cause.leaf, step);
    }
}

/// A provider that fails to implement a provider trait: a `#[check_providers]` entry, or a
/// provider's own method called directly (`CGP-E002`). [`Resolved::consumers`] names the provider
/// trait, which the provider lacks for [`Resolved::context`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderFailure {
    /// The provider, as the program writes its type.
    pub provider: String,
}

/// A call to one of CGP's extensible-data traits, a cast such as `CanUpcast`, a builder operation
/// such as `BuildField`, or an extractor operation (`CGP-E050`). It is worded with the plain trait
/// sentence, since these traits are not components.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataOperationFailure;

/// A call to a builder step, initializer, or composite from `#[builder]` or `#[cgp_builder]`,
/// recognized by its marker supertrait (`CGP-E051`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuilderStepFailure {
    /// The partial value that the step runs on, for the class sentence to name in words. An
    /// initializer runs on the context type itself, so it holds `None`.
    pub value: Option<PartialValue>,
}

/// A CGP consumer trait that is not implemented for its subject (`CGP-E001`), from a
/// `check_components!` entry, a consumer-method call, or an `impl` block of the trait itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsumerFailure;

/// Any other trait that fails: a hand-written wrapper such as `CanHandleApiSend`, or a `#[cgp_fn]`
/// blanket trait (`CGP-E003`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrapperFailure;

/// What the failing trait is, chosen by the anchor that matched the caret. It selects a block's
/// class code and how its class sentence names the trait.
#[derive(Debug, Clone, PartialEq, Eq, CgpData)]
pub enum ResolvedClass {
    /// A provider trait that a provider lacks.
    Provider(ProviderFailure),
    /// An operation of extensible data.
    DataOperation(DataOperationFailure),
    /// A builder step.
    BuilderStep(BuilderStepFailure),
    /// A consumer trait.
    Consumer(ConsumerFailure),
    /// Any other trait.
    Wrapper(WrapperFailure),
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
    pub causes: Causes<RealLeaf>,
}
