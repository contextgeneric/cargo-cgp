//! The question of whether a trait is a namespace.

use cgp::prelude::*;

use crate::HasDefIdType;

/// Telling a namespace from an ordinary trait.
#[cgp_component(NamespaceRecognizer)]
#[use_type(HasDefIdType.DefId)]
pub trait CanRecognizeNamespace {
    /// Whether `trait_did` is a namespace, the trait that a wiring key implements to have an entry
    /// in it: one that CGP defines, such as `DefaultNamespace`, or one that a program does.
    ///
    /// A program's namespace is known by an entry for a component or a path, or by a parent that is
    /// a namespace itself. The search through the parents ends eight levels up. A trait without
    /// either counts as an ordinary one, since a program can declare a trait of the same form for
    /// another purpose.
    fn is_namespace(&self, trait_did: DefId) -> bool;
}
