//! The types of the typed resolver's cache: the key and the fingerprint of a node, and what a kept
//! result names a definition by. None of them holds a lifetime of the compiler.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/cached-dependency-resolution.md`.

use cargo_cgp_cause::HasLeafType;
use cargo_cgp_facts::HasDefIdType;
use cargo_cgp_leaf::Leaf;
use cargo_cgp_rustc_walk::NodeKey;
use cargo_cgp_walk::{HasFingerprintType, HasNodeKeyType, ResolveCache};
use rustc_data_structures::fingerprint::Fingerprint;
use rustc_span::def_id::DefId;

/// Names the types of the walk's kept results without a context. The emitter owns the cache for the
/// whole compilation, so no type of it may name the lifetimes of the compiler's context. It only
/// fixes the types, and wires no component.
pub enum RustcWalkTypes {}

impl HasLeafType for RustcWalkTypes {
    type Leaf = Leaf;
}

impl HasDefIdType for RustcWalkTypes {
    type DefId = DefId;
}

impl HasFingerprintType for RustcWalkTypes {
    type Fingerprint = Fingerprint;
}

impl HasNodeKeyType for RustcWalkTypes {
    type NodeKey = NodeKey;
}

/// The walk's cache with the types of the compiler's context.
pub type RustcCache = ResolveCache<RustcWalkTypes>;
