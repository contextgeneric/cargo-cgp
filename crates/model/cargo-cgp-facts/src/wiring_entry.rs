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
    /// The entries on the struct or enum of `table`, whatever arguments an entry gives it, and
    /// whether a macro or the program wrote the impl. So the entries of `Store<u16>` are listed for
    /// `Store<u8>` too, and a decision on one instance compares each entry's own table.
    ///
    /// Entries that another crate wrote come first, and then this crate's in written order. The
    /// list is empty for a type that is no struct, enum, or union.
    fn wiring_entries(&self, table: Ty) -> Vec<WiringEntry>;

    /// The entries that this crate wrote, on any table. Those of one table stand together, in
    /// written order.
    fn local_wiring_entries(&self) -> Vec<WiringEntry>;
}
