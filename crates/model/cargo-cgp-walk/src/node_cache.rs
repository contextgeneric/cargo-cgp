//! What the walk keeps of the nodes that it has resolved.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/cached-dependency-resolution.md`.

use std::cell::RefCell;
use std::collections::HashMap;

use cgp::prelude::*;

use crate::{HasNodeKeyType, HasSubResultType};

/// The store of the walk's results, over the results and the keys of `Types`. It outlives every
/// context whose types hold a lifetime, so `Types` is then a marker that fixes the same types. The
/// walk calls itself on a shared context, so it changes the store through a shared borrow.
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
    /// The cached sub-result for `key`, or `None` when the store has none. A hit clones the stored
    /// value, and the borrow of the store ends with the call, so the walk never holds it while it
    /// resolves the nodes below.
    pub fn get(&self, key: &Types::NodeKey) -> Option<Types::SubResult> {
        self.entries.borrow().get(key).cloned()
    }

    /// Record the sub-result of a node. The store takes any result: the walk is what gives it only
    /// those of complete (untainted) non-terminal nodes.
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
