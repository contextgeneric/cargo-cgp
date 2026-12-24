//! The question of which entries a program's wiring holds.

use cgp::prelude::*;

use crate::{HasDefIdType, HasTyType};

/// An entry of a wiring table, over the context's types.
#[cgp_module(HasWiringEntryType)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub mod wiring_entry_types {
    use super::{HasDefIdType, HasTyType};

    /// One impl of `DelegateComponent`: the entry of a table for a key, or for every key.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct WiringEntry {
        /// The impl.
        pub impl_did: DefId,
        /// The table that the impl is for, a context or an aggregate provider, with the arguments
        /// that the impl gives it.
        pub table: Ty,
        /// The key, which is a type parameter where the entry covers every key, as a namespace join
        /// does.
        pub key: Ty,
    }
}

/// Listing the entries of a program's wiring.
#[cgp_component(WiringEntryLister)]
#[use_type(HasTyType.Ty, HasWiringEntryType.WiringEntry)]
pub trait CanListWiringEntries {
    /// The entries on the struct, enum, or union of `table`, whatever arguments an entry gives it,
    /// and whether a macro or the program wrote the impl. So the entries of `Store<u16>` are listed
    /// for `Store<u8>` too, and a decision on one instance compares each entry's own table.
    ///
    /// Entries that another crate wrote come first, and then this crate's in written order. A type
    /// of another kind has none.
    fn wiring_entries(&self, table: Ty) -> Vec<WiringEntry>;

    /// The entries that this crate wrote, on any table. Those of one table stand together, in
    /// written order.
    fn local_wiring_entries(&self) -> Vec<WiringEntry>;
}

/// Reading what a wiring entry maps its key to.
#[cgp_component(DelegateReader)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanReadDelegate {
    /// The type that the entry of the impl `impl_did` maps its key to, as the entry writes it, or
    /// `None` when the impl names no `Delegate`. The entry is one of a wiring table or of a
    /// namespace.
    ///
    /// The type is a provider, or a redirect to a path. The entry for every key that a namespace
    /// join writes names a parameter of its impl here, which stands for another type at each key.
    fn delegate_of(&self, impl_did: DefId) -> Option<Ty>;
}
