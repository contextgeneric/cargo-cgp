//! Deciding which statement a table lacks for a component whose entries no lookup reaches.

use cargo_cgp_facts::{
    CanDescribeKey, CanListWiringEntries, CanNameType, HasTyType, HasWiringEntryType, WiringEntry,
};
use cargo_cgp_wiring_key::WiringKey;
use cgp::prelude::*;

use crate::{CanListPathSegments, RoutingFacts, RoutingHint, is_under_path, routing_hint};

/// Finding what `DefaultNamespace` has for a component.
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

    /// Whether `DefaultNamespace` has an entry for the component whose key is `key`, whatever
    /// arguments the key has. The entry is a path to look the component up under, or a default
    /// provider. A context that joins the namespace cannot wire such a key itself.
    fn is_registered(&self, key: Ty) -> bool;
}

/// The namespace join or the `open` statement that `table` lacks for the component whose key is
/// `component`, when it wires entries for the component that no lookup reaches.
///
/// Postcondition: that of [`routing_hint()`], over the paths and the components among the keys of
/// `table`, whether one of its entries covers every key, and the path that the component registers.
/// `None` when `component` is no struct, as every component's key is one.
///
/// An entry is under the component's own key when its path starts with that type, however the
/// compiler prints it. An entry of another component with the same name does not count. Neither
/// does one whose key has other arguments, even when only a lifetime differs.
///
/// Precondition: `table` has no entry for the component, and that of [`CanDescribeKey`], which
/// prints the keys.
#[cgp_fn(CanDecideMissingRoute)]
#[uses(
    CanNameType,
    CanListWiringEntries,
    CanDescribeKey,
    CanListPathSegments,
    CanFindRegisteredPath
)]
#[use_type(HasTyType.Ty, HasWiringEntryType.{open WiringEntry})]
pub fn missing_route(&self, table: Ty, component: Ty) -> Option<RoutingHint> {
    self.type_name(component)?;
    let mut paths = Vec::new();
    let mut under_marker = false;
    let mut joins_nothing = true;
    let mut binds_registered_key = false;
    let entries: Vec<WiringEntry> = self.wiring_entries(table);
    for entry in &entries {
        match self.describe_key(entry.key, entry.impl_did) {
            Some(WiringKey::Path(path)) => {
                under_marker |= self.path_segments(entry.key).first() == Some(&component);
                paths.push(path);
            }
            Some(WiringKey::Blanket(_)) => joins_nothing = false,
            Some(WiringKey::Component(_)) => {
                binds_registered_key |= self.is_registered(entry.key);
            }
            _ => {}
        }
    }
    let under_registered_path = self
        .registered_path(component)
        .is_some_and(|registered| paths.iter().any(|path| is_under_path(path, &registered)));
    routing_hint(RoutingFacts {
        under_registered_path,
        under_marker,
        joins_nothing,
        binds_registered_key,
    })
}
