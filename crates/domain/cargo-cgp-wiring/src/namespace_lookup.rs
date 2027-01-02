//! Deciding the cause that an unmet lookup in a namespace is.

use cargo_cgp_facts::{HasTraitRefType, HasTyType};
use cgp::prelude::*;

use crate::{CanNameMissingEntry, WiringLeaf};

/// A lookup in a namespace or in a wiring table, over the context's types.
#[cgp_module(HasNamespaceLookupType)]
#[use_type(HasTyType.Ty)]
pub mod namespace_lookup_types {
    use super::HasTyType;

    /// The lookup of a key: a bound `path: Namespace<table>`, by which a table that joins the
    /// namespace looks one up, or a bound `table: DelegateComponent<key>` on the table itself.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct NamespaceLookup {
        /// The key that is looked up. In a namespace, it is the path of a redirect or a component's
        /// own key.
        pub key: Ty,
        /// The table that the lookup is for, with its lifetimes erased.
        pub table: Ty,
    }
}

/// Reading a bound as a lookup in a namespace.
#[cgp_component(NamespaceLookupReader)]
#[prefix(@cargo_cgp.wiring in DefaultNamespace)]
#[use_type(HasTraitRefType.TraitRef, HasNamespaceLookupType.NamespaceLookup)]
pub trait CanReadNamespaceLookup {
    /// The lookup that `bound` makes, or `None` when its trait is no namespace, as
    /// [`CanRecognizeNamespace`](cargo_cgp_facts::CanRecognizeNamespace) tells, or when it is on
    /// neither a path nor a component's key.
    ///
    /// A bound on an ordinary type says nothing of the key that a table lacks. The program can
    /// write one, and a `for` loop over a namespace or over the registered defaults of a component
    /// makes one for each key that it covers.
    ///
    /// The table is the last type of the bound. A trait that counts as a namespace and takes no
    /// table therefore gives the key as the table too.
    fn namespace_lookup(&self, bound: TraitRef) -> Option<NamespaceLookup>;

    /// The lookup that `bound` makes in a wiring table itself, or `None` when its trait is not
    /// `DelegateComponent`. The key can be of any kind.
    fn table_lookup(&self, bound: TraitRef) -> Option<NamespaceLookup>;

    /// Whether `bound` looks a key up, in a wiring table or in a namespace. The join of a namespace
    /// makes the first need one in the namespace, and the inheritance of a namespace makes the
    /// second need one in the parent.
    fn is_lookup(&self, bound: TraitRef) -> bool;
}

/// The cause that the unmet `bound` is, for a failure that is about `context` and under the
/// obligation `parent`, when it is a lookup in a namespace that a table's own lookup led to: a
/// table that joins the namespace, such as an aggregate provider, has no entry for the key. A table
/// that loops over a namespace asks it for an ordinary type, and lacks the entry for the key of its
/// own lookup.
///
/// Postcondition: `None` for a lookup that the program writes as a bound. An entry in the table
/// does not meet such a bound, which asks for one in the namespace. A bound is the program's when
/// no lookup stands above it, and on the context's own table always, since the search for a cause
/// ends at that table's lookup, before the namespaces that it joins.
///
/// Precondition: the lifetimes of `context` are erased.
#[cgp_fn(CanDecideNamespaceLookup)]
#[uses(CanReadNamespaceLookup, CanNameMissingEntry)]
#[use_type(HasTyType.Ty, HasTraitRefType.TraitRef, HasNamespaceLookupType.{open NamespaceLookup})]
pub fn unmet_namespace_lookup(
    &self,
    bound: TraitRef,
    context: Ty,
    parent: Option<TraitRef>,
) -> Option<WiringLeaf> {
    let above = parent.filter(|_| self.is_lookup(bound))?;
    let NamespaceLookup { key, table } = match self.namespace_lookup(bound) {
        Some(lookup) => self.is_lookup(above).then_some(lookup)?,
        None => self.table_lookup(above)?,
    };
    (table != context).then(|| WiringLeaf::MissingDispatchEntry(self.missing_entry(table, key)))
}
