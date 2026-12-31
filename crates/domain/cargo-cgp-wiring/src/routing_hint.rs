//! The statement a context's wiring lacks when no lookup reaches the entries it wires for a
//! component, decided over plain facts.

/// What a context joins, as a missing component's routing hint reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JoinedNamespace {
    /// The context joins no namespace.
    Nothing,
    /// The context joins a namespace that routes the component, such as `DefaultNamespace` or one
    /// that inherits it.
    Routing,
    /// The context joins this namespace, which does not route the component, e.g. `AppNamespace`.
    NotRouting(String),
    /// The context's wiring holds a blanket entry that is no namespace join, such as a bare-key
    /// `for` loop over `DefaultImpls1<Component>`, which a namespace join would overlap.
    OtherBlanket,
}

/// What is known of a component that a context does not wire, and the entries the
/// context wires instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoutingFacts {
    /// Whether the context wires a path entry under the path the component registers in
    /// `DefaultNamespace`, such as `@cgp.core.log.filter` for `LogFilterComponent`, as
    /// [`is_under_path`] tells.
    pub under_registered_path: bool,
    /// What the context joins.
    pub joined: JoinedNamespace,
    /// Whether the context wires a path entry under the component's own marker, such as
    /// `@ErrorRaiserComponent.String`.
    pub under_marker: bool,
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
/// Postcondition: when the context joins nothing, entries under the registered path give
/// `JoinNamespace`, and otherwise entries under the marker give `Open`; otherwise `None`. A join
/// beside another one, or beside another blanket entry, would overlap it, and `open` on a
/// registered component conflicts with a namespace's blanket join.
pub fn routing_hint(facts: RoutingFacts) -> Option<RoutingHint> {
    if facts.joined != JoinedNamespace::Nothing {
        return None;
    }
    if facts.under_registered_path {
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
