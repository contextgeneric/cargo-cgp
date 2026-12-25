//! What the typed resolver's cache is keyed by, and its types: a [`StableHash`] fingerprint of the
//! region-erased obligation and its root context, with owned, rustc-free values.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/cached-dependency-resolution.md`.

use cargo_cgp_cause::HasLeafType;
use cargo_cgp_leaf::Leaf;
use cargo_cgp_walk::{HasFingerprintType, HasNodeKeyType};
use rustc_data_structures::fingerprint::Fingerprint;
use rustc_data_structures::stable_hash::{StableHash, StableHasher};
use rustc_middle::ty::{self, Ty, TyCtxt};

use crate::resolve::walk::{ResolveCache, SubResult};

/// Names the types of the walk's kept results without a context. The emitter owns the cache for the
/// whole compilation, so no type of it may name the lifetimes of the compiler's context. It only
/// fixes the types, and wires no component.
pub enum RustcWalkTypes {}

impl HasLeafType for RustcWalkTypes {
    type Leaf = Leaf;
}

impl HasFingerprintType for RustcWalkTypes {
    type Fingerprint = Fingerprint;
}

impl HasNodeKeyType for RustcWalkTypes {
    type NodeKey = NodeKey;
}

/// The walk's cache with the types of the compiler's context.
pub type RustcCache = ResolveCache<RustcWalkTypes>;

/// The result of a node with the types of the compiler's context.
pub type RustcSubResult = SubResult<RustcWalkTypes>;

/// A `StableHash` fingerprint of an already region-erased obligation *alone* (no context), used for
/// the subtree reachable sets and the ancestor-disjointness check. The cycle guard compares
/// obligations without their contexts too, so both take the same ones for repeats.
pub fn pred_fingerprint<'tcx>(tcx: TyCtxt<'tcx>, pred: ty::PolyTraitClause<'tcx>) -> Fingerprint {
    tcx.with_stable_hashing_context(|mut hcx| {
        let mut hasher = StableHasher::new();
        pred.stable_hash(&mut hcx, &mut hasher);
        hasher.finish()
    })
}

/// Identity of a resolved node: a `StableHash` fingerprint of the region-erased obligation and its
/// root context.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct NodeKey {
    fingerprint: Fingerprint,
}

impl NodeKey {
    /// Build a key from an **already region-erased** obligation and its root context. The
    /// fingerprint is faithful because `StableHash` encodes each `DefId` by its stable path
    /// identity, so two same-named types from different modules never collide.
    pub fn new<'tcx>(
        tcx: TyCtxt<'tcx>,
        obligation: ty::PolyTraitClause<'tcx>,
        context: Ty<'tcx>,
    ) -> Self {
        let fingerprint = tcx.with_stable_hashing_context(|mut hcx| {
            let mut hasher = StableHasher::new();
            obligation.stable_hash(&mut hcx, &mut hasher);
            context.stable_hash(&mut hcx, &mut hasher);
            hasher.finish()
        });
        Self { fingerprint }
    }
}
