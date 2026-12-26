//! Deciding the cause that an unmet lookup in a namespace is.

use cargo_cgp_facts::{HasTraitRefType, HasTyType};
use cgp::prelude::*;

use crate::{CanFindSimilarPath, CanNameMissingEntry, CanNameUnreachedPath, WiringLeaf};

/// A lookup in a namespace, over the context's types.
#[cgp_module(HasNamespaceLookupType)]
#[use_type(HasTyType.Ty)]
pub mod namespace_lookup_types {
    use super::HasTyType;

    /// A bound `path: Namespace<table>`, by which a table that joins the namespace looks a key up.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct NamespaceLookup {
        /// The key that is looked up, which is the path of a redirect or a component's own key.
        pub key: Ty,
        /// The table that the lookup is for, with its lifetimes erased.
        pub table: Ty,
    }
}

/// Reading a bound as a lookup in a namespace.
#[cgp_component(NamespaceLookupReader)]
#[use_type(HasTraitRefType.TraitRef, HasNamespaceLookupType.NamespaceLookup)]
pub trait CanReadNamespaceLookup {
    /// The lookup that `bound` makes, or `None` when its trait is no namespace, as
    /// [`CanRecognizeNamespace`](cargo_cgp_facts::CanRecognizeNamespace) tells, or when it is on
    /// neither a path nor a component's key.
    ///
    /// A table looks an ordinary type up in a namespace only by a bound that the program writes.
    /// The entry is then missing from the namespace, and wiring the table for the type adds none.
    ///
    /// The table is the last type of the bound. A trait that counts as a namespace and takes no
    /// table therefore gives the key as the table too.
    fn namespace_lookup(&self, bound: TraitRef) -> Option<NamespaceLookup>;
}

/// The cause that the unmet `bound` is, when it is a lookup in a namespace: a redirect was followed
/// to a key that nothing ends. `None` when it is no such lookup.
///
/// Postcondition: a lookup for the context's own table gives a path that the context does not wire,
/// with its near miss as the entry wrote it. A lookup for any other table, an aggregate provider
/// that joins the namespace itself, gives the entry that the provider lacks.
///
/// Precondition: the lifetimes of `context` are erased.
#[cgp_fn(CanDecideNamespaceLookup)]
#[uses(
    CanReadNamespaceLookup,
    CanNameMissingEntry,
    CanFindSimilarPath,
    CanNameUnreachedPath
)]
#[use_type(HasTyType.Ty, HasTraitRefType.TraitRef, HasNamespaceLookupType.{open NamespaceLookup})]
pub fn unmet_namespace_lookup(&self, bound: TraitRef, context: Ty) -> Option<WiringLeaf> {
    let NamespaceLookup { key, table } = self.namespace_lookup(bound)?;
    Some(if table == context {
        let similar = self.similar_path(context, key);
        WiringLeaf::MissingRedirectWiring(self.unreached_path(context, key, similar, None))
    } else {
        WiringLeaf::MissingDispatchEntry(self.missing_entry(table, key))
    })
}
