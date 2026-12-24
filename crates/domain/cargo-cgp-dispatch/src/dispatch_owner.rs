//! Which implementation gives a dispatched variant's associated type, decided over facts the
//! driver reads, so the decision is tested without a compiler.

use cargo_cgp_bounds::DispatchMismatchOwner;

/// What the driver reads about a projection mismatch directly below a dispatch walk's step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DispatchMismatchFacts {
    /// Whether the mismatched trait is a component's provider trait, as under `#[derive_dispatch]`.
    pub provider_trait: bool,
    /// Whether the mismatched trait is a `#[cgp_auto_dispatch]` trait.
    pub auto_dispatch_trait: bool,
    /// Whether the projection's `Self` is `UseContext`, `UseDispatch`'s default inner provider.
    pub on_use_context: bool,
}

/// Where the owner of a dispatched variant's associated type comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DispatchMismatchShape {
    /// The projection's own `Self` gives the type, as this kind of owner.
    Owner(DispatchMismatchOwner),
    /// `UseContext` names no implementation, so the owner is searched for in the context's wiring.
    SearchWiring,
    /// The type comes from the enum, such as a payload's imported `Error` under receiver dispatch,
    /// so no first-variant help applies.
    FromEnum,
}

/// The shape of a projection mismatch below a dispatch walk's step.
///
/// Postcondition: a provider trait gives `SearchWiring` on `UseContext` and `Owner(Provider)`
/// otherwise; any other trait gives `Owner(PayloadImpl)` when it is a `#[cgp_auto_dispatch]` trait
/// and `FromEnum` otherwise.
pub fn dispatch_mismatch_shape(facts: DispatchMismatchFacts) -> DispatchMismatchShape {
    match (facts.provider_trait, facts.on_use_context) {
        (true, true) => DispatchMismatchShape::SearchWiring,
        (true, false) => DispatchMismatchShape::Owner(DispatchMismatchOwner::Provider),
        (false, _) if facts.auto_dispatch_trait => {
            DispatchMismatchShape::Owner(DispatchMismatchOwner::PayloadImpl)
        }
        (false, _) => DispatchMismatchShape::FromEnum,
    }
}

/// What the driver reads about one hop of the search from `UseContext` through the context's
/// wiring: the clause of the provider trait or its consumer trait that the hop reaches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WiringHopFacts {
    /// Whether the clause is of the consumer trait.
    pub consumer_hop: bool,
    /// Whether the clause is of the provider trait.
    pub provider_hop: bool,
    /// Whether the clause's `Self` is the provider trait's context.
    pub on_context: bool,
    /// Whether the clause's `Self` is a type of the checked crate with an impl of the clause's
    /// trait of its own, not only the delegation blanket.
    pub own_impl: bool,
}

/// Where one hop of the search leaves it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WiringHop {
    /// The hop reached what gives the type.
    Found(DispatchMismatchOwner),
    /// The hop is routing, such as the context's delegation or an aggregate provider's, so the
    /// search continues through its clauses.
    Continue,
}

/// The outcome of one hop of the search for the owner of a dispatched variant's type.
///
/// Postcondition: a consumer hop on the context with an impl of its own gives
/// `Found(PayloadImpl)`, the payload's own impl under receiver dispatch; a provider hop off the
/// context with an impl of its own gives `Found(Provider)`; every other hop gives `Continue`.
pub fn wiring_hop(facts: WiringHopFacts) -> WiringHop {
    if !facts.own_impl {
        return WiringHop::Continue;
    }
    match (facts.consumer_hop, facts.provider_hop, facts.on_context) {
        (true, _, true) => WiringHop::Found(DispatchMismatchOwner::PayloadImpl),
        (_, true, false) => WiringHop::Found(DispatchMismatchOwner::Provider),
        _ => WiringHop::Continue,
    }
}
