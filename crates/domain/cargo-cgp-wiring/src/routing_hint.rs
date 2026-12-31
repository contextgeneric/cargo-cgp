//! The statement a context's wiring lacks when no lookup reaches the entries it wires for a
//! component, decided over plain facts.

/// What is known of a component that a context does not wire, and the entries the
/// context wires instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoutingFacts {
    /// Whether the context wires a path entry under the path the component registers in
    /// `DefaultNamespace`, such as `@cgp.core.log.filter` for `LogFilterComponent`, as
    /// [`is_under_path`] tells.
    pub under_registered_path: bool,
    /// Whether the context wires a path entry under the component's own marker, such as
    /// `@ErrorRaiserComponent.String`.
    pub under_marker: bool,
    /// Whether the context's wiring has no entry for every key. The join of a namespace is one, and
    /// so is a bare-key `for` loop over a table such as `DefaultImpls1<Component>`.
    pub joins_nothing: bool,
    /// Whether the context wires a component by its key that registers a path in
    /// `DefaultNamespace`, which redirects that key too. An `open` statement is such an entry.
    pub binds_registered_key: bool,
}

/// The statement a context's wiring lacks when no lookup reaches the entries it wires for a
/// component.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RoutingHint {
    /// Join `DefaultNamespace`, through which the component reaches its registered path.
    JoinNamespace,
    /// Open the component, whose redirect reaches the entries under its marker.
    Open,
}

/// The statement a context's wiring lacks for a component it does not wire, when no lookup reaches
/// the entries it wires for the component.
///
/// Postcondition: `None` beside an entry for every key, which a join would overlap, and which can
/// be a join that `open` conflicts with. Otherwise, `JoinNamespace` for entries under the
/// registered path when no key would conflict, then `Open` for entries under the marker, and else
/// `None`.
pub fn routing_hint(facts: RoutingFacts) -> Option<RoutingHint> {
    if !facts.joins_nothing {
        return None;
    }
    if facts.under_registered_path && !facts.binds_registered_key {
        return Some(RoutingHint::JoinNamespace);
    }
    facts.under_marker.then_some(RoutingHint::Open)
}

/// Whether the wiring key `entry` lies on the path `path`, both written as `@`-paths: one's
/// segments start the other's, as `@cgp.core.log.filter` does
/// `@cgp.core.log.filter.LogFilterComponent`, and as `@ErrorRaiserComponent.String` extends
/// `@ErrorRaiserComponent`.
pub fn is_under_path(entry: &str, path: &str) -> bool {
    let entry: Vec<&str> = entry.trim_start_matches('@').split('.').collect();
    let path: Vec<&str> = path.trim_start_matches('@').split('.').collect();
    let shared = entry.len().min(path.len());
    entry[..shared] == path[..shared]
}
