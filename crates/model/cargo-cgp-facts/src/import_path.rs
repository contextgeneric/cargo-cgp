//! The question of how a program can import an item.

use cgp::prelude::*;

use crate::HasDefIdType;

/// Finding the path that imports an item.
#[cgp_component(ImportPathFinder)]
#[use_type(HasDefIdType.DefId)]
pub trait CanFindImportPath {
    /// The path that a `use` imports `item` by, or `None` when the search finds none.
    ///
    /// An item of this crate has the path of its declaration, `crate::` first, also where a module
    /// on it is private to another part of the crate. An item of another crate has the shortest
    /// public path through a crate that this one depends on directly, with its re-exports, as in
    /// `cgp::core::error::ErrorTypeProviderComponent`. The search goes six modules deep, the crate
    /// included, and leaves out the module that CGP's macros import from.
    fn import_path(&self, item: DefId) -> Option<String>;
}
