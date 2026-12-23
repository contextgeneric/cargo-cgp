//! Causes in what a component is wired to: a type that is no provider, a provider for other
//! arguments, or a hand-written entry without an `IsProviderFor` impl.

use cgp::prelude::*;

use crate::diagnosis::leaf::{EntryFix, NotAProviderFix};

/// A cause in what a component is wired to. Each variant has the name it has in
/// [`Leaf`](crate::diagnosis::Leaf), so the enum widens into that one.
#[derive(Debug, Clone, PartialEq, Eq, Hash, CgpData)]
pub enum ProviderLeaf {
    /// A type wired where a provider was expected.
    NotAProvider(NotAProvider),
    /// A provider that implements its trait for other arguments.
    ProviderForOtherArguments(ProviderForOtherArguments),
    /// A hand-written entry without an `IsProviderFor` impl.
    WiringWithoutProviderFor(WiringWithoutProviderFor),
}

/// A type wired where a *provider* was expected that does not implement the provider trait at all.
/// A higher-order provider's inner slot (or any wiring position that expects a provider) is filled
/// with a type that has no impl of the provider trait, such as a request type wired where a handler
/// provider belongs. Distinct from [`MissingDispatchEntry`](super::MissingDispatchEntry): the owner
/// is not a delegation table missing one key, it is simply not a provider, so the fix is to use an
/// actual provider (e.g. wrap it in the endpoint handler), not to add a wiring entry.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NotAProvider {
    /// The type wired where a provider was expected, e.g. `QueryBalanceRequest`.
    pub provider: String,
    /// The provider trait it fails to implement, e.g. `ApiHandler`.
    pub provider_trait: String,
    /// What a `help` names. Like [`NearMiss`](super::NearMiss), it is not part of the leaf's
    /// identity.
    pub fix: NotAProviderFix,
}

/// A provider that implements the provider trait, but not for the context or the component
/// arguments the wiring uses it with: a provider written for one context and wired on another,
/// or a pipeline stage whose input type is not the type the stage before it produces. Distinct
/// from [`NotAProvider`]: the provider does implement the trait, for other arguments, so
/// the fix is a provider for these arguments, or other arguments for this provider.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProviderForOtherArguments {
    /// The provider, e.g. `GreetPerson`.
    pub provider: String,
    /// The provider trait it implements for other arguments, e.g. `Greeter`.
    pub provider_trait: String,
    /// The parameter whose argument no impl of the provider accepts: `None` for the context,
    /// or the provider trait's name for a component parameter, e.g. `Input`.
    pub param: Option<String>,
    /// The arguments the provider's impls take for that parameter, as the impls write them and
    /// in their order, e.g. `["Person"]`.
    pub provided: Vec<String>,
    /// The argument the wiring gives that parameter, e.g. `Robot`.
    pub required: String,
}

/// A component the context wires through a hand-written `DelegateComponent` impl, with no
/// `IsProviderFor` impl beside it. `delegate_components!` writes both, and a consumer call
/// needs the context's `IsProviderFor` as well as its delegate, so a check of the component
/// passes while every call fails.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct WiringWithoutProviderFor {
    /// The component the context wires, e.g. `GreeterComponent`.
    pub component: String,
    /// The context, e.g. `App`.
    pub owner: String,
    /// The provider the hand-written impl delegates to, for the `help`, when the impl is one the
    /// program wrote. Like [`NearMiss`](super::NearMiss), it is not part of the leaf's identity.
    pub delegate: EntryFix,
}
