//! The question of how a program wrote the key of a wiring entry.

use cargo_cgp_wiring_key::WiringKey;
use cgp::prelude::*;

use crate::{HasDefIdType, HasTyType};

/// Describing the key of a wiring entry, with each type in it by its own name.
#[cgp_component(OwnNameKeyDescriber)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanDescribeKeyByOwnName {
    /// The key `key` of the entry that the impl `impl_did` stands for, or `None` when it has no
    /// wording as a key.
    ///
    /// A key that is a type parameter itself stands for every key, and reads as the trait that
    /// bounds it in the impl. It has no wording when no trait does. A parameter in a path or in an
    /// ordinary type reads by its name, as in `Vec<T>`. A path has no wording when `Path!` cannot
    /// write one of its segments.
    ///
    /// A type prints by its own name, as [`CanPrintTyByOwnName`](crate::CanPrintTyByOwnName) has
    /// it, also before any diagnostic printed one. The compiler works out which paths it can
    /// shorten at the first such print, which takes the lock that the emitter holds, so a decision
    /// on an error whose message names no type asks here.
    fn describe_key_by_own_name(&self, key: Ty, impl_did: DefId) -> Option<WiringKey>;
}

/// Describing the key of a wiring entry, with each type in it as the compiler's messages name it.
#[cgp_component(KeyDescriber)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanDescribeKey {
    /// The key `key` of the entry that the impl `impl_did` stands for, or `None` when it has no
    /// wording as a key, as [`CanDescribeKeyByOwnName`] has it.
    ///
    /// A type prints by its shortest path, so two types of one name read apart.
    ///
    /// Precondition: the error that the decision is on names a type, so the compiler has worked out
    /// its shortest paths. A decision on another error asks [`CanDescribeKeyByOwnName`].
    fn describe_key(&self, key: Ty, impl_did: DefId) -> Option<WiringKey>;
}
