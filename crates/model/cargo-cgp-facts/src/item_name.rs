//! The question of what a definition is called.

use cgp::prelude::*;

use crate::HasDefIdType;

/// Naming a definition.
#[cgp_component(ItemNamer)]
#[use_type(HasDefIdType.DefId)]
pub trait CanNameItem {
    /// The name of `item` as its declaration writes it, without its path.
    ///
    /// Precondition: `item` has a name, as a trait or a struct has and an impl has not.
    fn item_name(&self, item: DefId) -> String;
}
