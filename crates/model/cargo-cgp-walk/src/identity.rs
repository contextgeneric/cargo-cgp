//! The questions of when two nodes of the walk are the same one.

use std::hash::Hash;

use cargo_cgp_facts::{HasObligationType, HasTyType};
use cgp::prelude::*;

/// The type of what stands for an obligation in a set: a hash of it on the compiler's context.
#[cgp_type]
pub trait HasFingerprintType {
    /// What stands for an obligation, without holding any of its types.
    type Fingerprint: Copy + Eq + Hash;
}

/// The type of what a result of the walk is kept by.
#[cgp_type]
pub trait HasNodeKeyType {
    /// What stands for an obligation and the context that it is followed for, without holding any
    /// of their types.
    type NodeKey: Eq + Hash;
}

/// Leaving the lifetimes out of an obligation.
#[cgp_component(LifetimeEraser)]
#[use_type(HasObligationType.Obligation)]
pub trait CanEraseLifetimes {
    /// The obligation `obligation` with each of its lifetimes erased, so two that differ by a
    /// lifetime alone become equal. One that is generic over a lifetime stays so, whatever the
    /// program calls it.
    fn erase_lifetimes(&self, obligation: Obligation) -> Obligation;
}

/// Standing for an obligation in a set.
#[cgp_component(ObligationFingerprinter)]
#[use_type(HasObligationType.Obligation, HasFingerprintType.Fingerprint)]
pub trait CanFingerprint {
    /// What stands for `obligation`. Two obligations share it when they are equal, and otherwise
    /// only when their hashes collide.
    ///
    /// Precondition: the lifetimes of `obligation` are erased, as [`CanEraseLifetimes`] does.
    fn fingerprint(&self, obligation: Obligation) -> Fingerprint;
}

/// Naming a node of the walk.
#[cgp_component(NodeKeyBuilder)]
#[use_type(HasObligationType.Obligation, HasTyType.Ty, HasNodeKeyType.NodeKey)]
pub trait CanBuildNodeKey {
    /// The key of the node that follows `obligation` for `context`. Two nodes share it when both
    /// their obligations and their contexts are equal, and otherwise only when hashes collide.
    ///
    /// Precondition: the lifetimes of both are erased.
    fn node_key(&self, obligation: Obligation, context: Ty) -> NodeKey;
}
