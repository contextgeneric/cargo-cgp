//! The questions of which entries a program's wiring holds, and of what an entry maps its key to.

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
    /// The entries of `table`, a struct, an enum, or a union, whether a macro or the program wrote
    /// the impl. An entry of `<T> Store<T>` is one of `Store<u8>`, and one of `Store<u16>` is not.
    ///
    /// An entry whose table differs from `table` only in a lifetime, in what an associated type
    /// stands for, or in that it takes one type twice is listed too.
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

/// Reading what an entry for every key maps one key to.
#[cgp_component(JoinedDelegateReader)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanReadJoinedDelegate {
    /// The type that the entry of the impl `join_did` maps `key` to, where the entry covers every
    /// key, as the join of a namespace, its inheritance from a parent, or a loop over a table does.
    /// `join_key` is the key of that entry, a parameter of the impl.
    ///
    /// The answer is `None` when the namespace or the table has no entry for `key`, and when `key`
    /// holds a type parameter. It is also `None` for an impl that the program wrote without a bound
    /// on `join_key`, which names no namespace or table. Lifetimes are erased from the answer.
    fn joined_delegate(&self, join_did: DefId, join_key: Ty, key: Ty) -> Option<Ty>;
}

/// Telling a redirect from a provider.
#[cgp_component(RedirectRecognizer)]
#[use_type(HasTyType.Ty)]
pub trait CanRecognizeRedirect {
    /// Whether `delegate`, what an entry maps its key to, is a redirect to a path: CGP's
    /// `RedirectLookup`, and not a type of the program with that name.
    fn is_redirect(&self, delegate: Ty) -> bool;
}

/// Reading the path that a wiring entry redirects to.
#[cgp_component(RedirectReader)]
#[use_type(HasTyType.Ty)]
pub trait CanReadRedirect {
    /// The path that `delegate`, what an entry maps its key to, looks the key up under, such as
    /// `@app.GreeterComponent`. `None` when `delegate` is a provider and no redirect, and when the
    /// path has no spelling in a program.
    ///
    /// A type in the path prints as in the compiler's own messages, by its shortest path. A
    /// parameter in the path prints by its name, except for the one that a macro adds at the end,
    /// which is left out.
    ///
    /// Precondition: the error that the decision is on names a type, so the compiler has worked out
    /// its shortest paths.
    fn redirect_path(&self, delegate: Ty) -> Option<String>;
}

/// Telling the trait of a table's entries from any other.
#[cgp_component(TableLookupRecognizer)]
#[use_type(HasDefIdType.DefId)]
pub trait CanRecognizeTableLookup {
    /// Whether `trait_did` is CGP's `DelegateComponent`, which a type implements for each key that
    /// its wiring has an entry for. A requirement of it that fails is an entry that is missing.
    fn is_table_lookup(&self, trait_did: DefId) -> bool;
}
