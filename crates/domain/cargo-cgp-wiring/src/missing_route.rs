//! Deciding which statement a table lacks for a component whose entries no lookup reaches.

use cargo_cgp_facts::{
    CanDescribeKey, CanListWiringEntries, CanNameType, CanReadJoinedDelegate, HasDefIdType,
    HasTyType, HasWiringEntryType, WiringEntry,
};
use cargo_cgp_wiring_key::WiringKey;
use cgp::prelude::*;

use crate::{JoinedNamespace, RoutingFacts, RoutingHint, is_under_path, routing_hint};

/// Reading which namespace an entry for every key joins.
#[cgp_component(NamespaceJoinReader)]
#[prefix(@cargo_cgp.wiring in DefaultNamespace)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub trait CanReadNamespaceJoin {
    /// The namespace that the entry of the impl `join_did` joins, where the entry covers every key,
    /// and `join_key`, its key, is a parameter of the impl. `None` when the entry is a loop over a
    /// table that takes arguments of its own, such as `DefaultImpls1<EncoderComponent>`, and when
    /// no trait bounds the key.
    ///
    /// The bound alone decides. A loop over every key of a namespace writes the same impl as a
    /// join, so it counts as one, and so does a hand-written impl whose key is bounded by any trait
    /// with one argument.
    fn joined_namespace(&self, join_did: DefId, join_key: Ty) -> Option<DefId>;

    /// Whether `namespace` is CGP's own `DefaultNamespace`, in which `#[prefix]` registers a
    /// component.
    fn is_default_namespace(&self, namespace: DefId) -> bool;
}

/// Finding the path that a component is registered under.
#[cgp_component(RegisteredPathFinder)]
#[prefix(@cargo_cgp.wiring in DefaultNamespace)]
#[use_type(HasTyType.Ty)]
pub trait CanFindRegisteredPath {
    /// The path under which `DefaultNamespace` looks up the component whose key is `key`, whatever
    /// arguments the key has, such as `@cgp.core.log.filter.LogFilterComponent`. `None` when the
    /// component registers no path there, and when the path has no spelling in a program.
    ///
    /// Precondition: the error that the decision is on names a type, so the compiler has worked out
    /// its shortest paths, by which a type in the path prints.
    fn registered_path(&self, key: Ty) -> Option<String>;
}

/// What the entry `join` of a table, which covers every key by the trait named `bound`, means for
/// the component whose key is `component`.
#[cgp_fn(CanReadJoinForComponent)]
#[uses(CanReadNamespaceJoin, CanReadJoinedDelegate)]
#[use_type(HasTyType.Ty, HasWiringEntryType.{open WiringEntry})]
pub fn join_for_component(
    &self,
    join: &WiringEntry,
    bound: String,
    component: Ty,
) -> JoinedNamespace {
    let Some(namespace) = self.joined_namespace(join.impl_did, join.key) else {
        return JoinedNamespace::OtherBlanket;
    };
    let routes = self.is_default_namespace(namespace)
        || self
            .joined_delegate(join.impl_did, join.key, component)
            .is_some();
    if routes {
        JoinedNamespace::Routing
    } else {
        JoinedNamespace::NotRouting(bound)
    }
}

/// The namespace join, the inheritance, or the `open` statement that `table` lacks for the
/// component whose key is `component`, when it wires entries for the component that no lookup
/// reaches.
///
/// Postcondition: that of [`routing_hint()`], over the paths among the keys of `table`, the last of
/// its entries that cover every key, and the path that the component registers. `None` when
/// `component` is no struct, as every component's key is one.
///
/// Precondition: `table` has no entry for the component, and that of [`CanDescribeKey`], which
/// prints the keys.
#[cgp_fn(CanDecideMissingRoute)]
#[uses(
    CanNameType,
    CanListWiringEntries,
    CanDescribeKey,
    CanReadJoinForComponent,
    CanFindRegisteredPath
)]
#[use_type(HasTyType.Ty, HasWiringEntryType.{open WiringEntry})]
pub fn missing_route(&self, table: Ty, component: Ty) -> Option<RoutingHint> {
    let marker_path = format!("@{}", self.type_name(component)?);
    let mut paths = Vec::new();
    let mut joined = JoinedNamespace::Nothing;
    let entries: Vec<WiringEntry> = self.wiring_entries(table);
    for entry in &entries {
        match self.describe_key(entry.key, entry.impl_did) {
            Some(WiringKey::Path(path)) => paths.push(path),
            Some(WiringKey::Blanket(bound)) => {
                joined = self.join_for_component(entry, bound, component);
            }
            _ => {}
        }
    }
    let wires_under = |path: &str| paths.iter().any(|wired| is_under_path(wired, path));
    routing_hint(RoutingFacts {
        under_registered_path: self
            .registered_path(component)
            .is_some_and(|registered| wires_under(&registered)),
        joined,
        under_marker: wires_under(&marker_path),
    })
}
