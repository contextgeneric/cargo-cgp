//! What the walk keeps of the nodes that it has resolved.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/cached-dependency-resolution.md`.

use std::cell::RefCell;
use std::collections::HashMap;

use cargo_cgp_walk::HasNodeKeyType;
use cgp::prelude::*;

use crate::resolve::walk::HasSubResultType;

/// The per-compilation resolver cache, over the results and the keys of `Types`. The cache outlives
/// every context whose types hold a lifetime, so `Types` is then a marker that fixes the same
/// types. Interior mutability so it is reachable both through the `&self` emitter and from inside a
/// `ty::tls::with` closure; owned values so entries outlive the inference contexts they were read
/// from and persist for the whole compilation.
pub struct ResolveCache<Types: HasNodeKeyType + HasSubResultType> {
    entries: RefCell<HashMap<Types::NodeKey, Types::SubResult>>,
}

impl<Types: HasNodeKeyType + HasSubResultType> Default for ResolveCache<Types> {
    /// An empty cache.
    fn default() -> Self {
        Self {
            entries: RefCell::new(HashMap::new()),
        }
    }
}

impl<Types> ResolveCache<Types>
where
    Types: HasNodeKeyType + HasSubResultType<SubResult: Clone>,
{
    /// The cached sub-result for `key`, or `None` when the node has not been resolved yet. A hit
    /// clones the stored value; the borrow is released before the clone returns, so the memo never
    /// holds it across the compute that follows a miss.
    pub fn get(&self, key: &Types::NodeKey) -> Option<Types::SubResult> {
        self.entries.borrow().get(key).cloned()
    }

    /// Record a complete node's sub-result. Only complete (untainted) non-terminal nodes are ever
    /// inserted; see the walk.
    pub fn insert(&self, key: Types::NodeKey, value: Types::SubResult) {
        self.entries.borrow_mut().insert(key, value);
    }
}

/// A context that holds the walk's cache.
pub trait HasResolveCache {
    /// Names the types of the cache, which are the context's own.
    type CacheTypes: HasNodeKeyType + HasSubResultType;

    /// The cache.
    fn resolve_cache(&self) -> &ResolveCache<Self::CacheTypes>;
}

/// Keeping the result of a node, and finding it again.
#[cgp_component(NodeKeeper)]
#[use_type(HasNodeKeyType.NodeKey, HasSubResultType.SubResult)]
pub trait CanKeepNode {
    /// The result that was kept by `key`, or `None` when there is none.
    fn kept_node(&self, key: &NodeKey) -> Option<SubResult>;

    /// Keep `result` by `key`, in place of one that was kept by it before.
    fn keep_node(&self, key: NodeKey, result: SubResult);
}

/// Keeps each result in the context's [`ResolveCache`].
#[cgp_impl(new KeepInCache)]
#[use_type(HasNodeKeyType.NodeKey, HasSubResultType.SubResult)]
#[uses(
    HasSubResultType<SubResult: Clone>,
    HasResolveCache<
        CacheTypes: HasNodeKeyType<NodeKey = NodeKey> + HasSubResultType<SubResult = SubResult>,
    >
)]
impl NodeKeeper {
    fn kept_node(&self, key: &NodeKey) -> Option<SubResult> {
        self.resolve_cache().get(key)
    }

    fn keep_node(&self, key: NodeKey, result: SubResult) {
        self.resolve_cache().insert(key, result);
    }
}
