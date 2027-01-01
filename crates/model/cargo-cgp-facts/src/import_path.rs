//! The questions of how a program can import an item, and what it calls one that it has imported.

use cgp::prelude::*;

use crate::HasDefIdType;

/// Finding the path that imports an item.
#[cgp_component(ImportPathFinder)]
#[use_type(HasDefIdType.DefId)]
pub trait CanFindImportPath {
    /// The path that a `use` in the module around `owner` imports `item` by, or `None` when the
    /// search finds none. Without an `owner`, the `use` is at the root of the crate.
    ///
    /// An item of this crate has the path of its declaration, `crate::` first. It has none where
    /// the module cannot see a part of that path, or where the body of a function declares the
    /// item. A re-export that the module can see is not searched for, apart from that of an
    /// abstract type's key, which has the path beside its trait. An item of another crate has the
    /// shortest public path through a crate that this one depends on directly, with its re-exports,
    /// as in `cgp::core::error::ErrorTypeProviderComponent`. The search goes six modules deep, the
    /// crate included, and leaves out the module that CGP's macros import from.
    ///
    /// Precondition: `owner` is a definition of this crate.
    fn import_path(&self, item: DefId, owner: Option<DefId>) -> Option<String>;
}

/// Naming an item as a module of this crate writes it.
#[cgp_component(ScopeNamer)]
#[use_type(HasDefIdType.DefId)]
pub trait CanNameInScope {
    /// The name, without a path, by which the module around `owner` has the type, the trait, or the
    /// module `item`: that of its declaration there, or that of a `use`, which can rename it. A
    /// glob counts, also one that reaches the item through further globs. The first name counts
    /// when the module has several, and one from a glob comes last. A name that is a keyword has
    /// its `r#`, as the program writes it.
    ///
    /// `None` when the module has no name for the item, also after `use … as _`. Neither the
    /// names of the prelude nor those that only the body of a function has are found, and one that
    /// a glob brings in can be missed beside another glob that leads to the same module.
    ///
    /// Precondition: `owner` is a definition of this crate.
    fn name_in_scope(&self, item: DefId, owner: DefId) -> Option<String>;
}

/// Telling whether a definition can use an item by a name.
#[cgp_component(NameScopeChecker)]
#[use_type(HasDefIdType.DefId)]
pub trait CanCheckNameInScope {
    /// Whether `name`, without a path, stands for the type, the trait, or the module `item` where
    /// the definition `owner` is declared. The declarations and the `use` items of the blocks
    /// around `owner` count, from the inside out, and then those of its module. What the body of
    /// `owner` itself imports does not, since its signature cannot use it.
    ///
    /// The limits of [`CanNameInScope`] hold here too: the names of the prelude are not found, and
    /// one that a glob brings in can be missed beside another glob that leads to the same module.
    ///
    /// Precondition: `owner` is a definition of this crate.
    fn is_in_scope_as(&self, item: DefId, name: &str, owner: DefId) -> bool;
}
