//! Causes in a context's wiring or in a provider's table: an entry that is missing.

// `CgpData` generates an enum with the variants of `WiringLeaf`, which the crate does not publish,
// so Clippy asks to shorten them. Each has the name of its struct.
#![expect(clippy::enum_variant_names)]

use cgp::prelude::*;

use crate::{MissingRedirectWiringFix, MissingWiringFix};

/// A cause in a context's wiring or in a provider's table. Each variant has the name of its struct,
/// as in the enum that holds every domain's causes, so this one widens into that one.
#[derive(Debug, Clone, PartialEq, Eq, Hash, CgpData)]
pub enum WiringLeaf {
    /// A component that the context does not wire.
    MissingWiring(MissingWiring),
    /// A redirect path that no entry terminates.
    MissingRedirectWiring(MissingRedirectWiring),
    /// An entry that a provider's table lacks.
    MissingDispatchEntry(MissingDispatchEntry),
}

/// An abstract type that a table does not bind, as a message names it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UnboundType {
    /// The type's name with the arguments of its key, such as `Scalar` or `Value<NameTag>`.
    pub name: String,
    /// The trait that declares the type, with the arguments that the lookup gives it, such as
    /// `HasLabelType<u64>`.
    pub trait_name: String,
}

/// A component the wiring needs but the context does not delegate at all: the
/// `DelegateComponent<Marker>` bound has no impl, so no provider is chosen for it. Parallel
/// to a genuinely missing field, but the fix is to wire the component rather than add a
/// field. The emitter renders this as a tree-first diagnostic of its own, with a lead naming
/// the component to wire.
#[derive(Debug, Clone, PartialEq, Eq, Hash, HasField)]
pub struct MissingWiring {
    /// The component marker the context does not wire, e.g. `BarProviderComponent`: the name
    /// the programmer writes on the left of a `delegate_components!` entry to fix it.
    pub component: String,
    /// The context that must wire the component, e.g. `App`.
    pub owner: String,
    /// The abstract type that the key binds, which a message names in place of the key. `None` for
    /// any other component, and for a type that no `type` statement can bind here.
    pub abstract_type: Option<UnboundType>,
    /// What a `help` names. It is not part of the leaf's identity.
    pub fix: MissingWiringFix,
}

/// A non-context delegation table that has no entry for a key it is asked to resolve. The owner is
/// a *provider* that delegates: an [aggregate
/// provider](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/concepts/aggregate-providers.md)
/// missing a component wiring, or a
/// [`UseDelegate`](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/reference/providers/use_delegate.md)
/// / `UseInputDelegate` dispatch table missing a branch for the type it dispatches on (a `Code`
/// fragment or an `Input` value's type). Parallel to [`MissingWiring`], but the owner is a provider
/// table rather than the context: the fix is to add the entry to *that provider's* table (or feed
/// the stage a type the table already covers), not to wire a component on the context.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MissingDispatchEntry {
    /// The key with no entry: a component marker (`BarProviderComponent`) for an aggregate
    /// provider, a redirect path (`@HandlerComponent.Code.Input`) for an aggregate provider
    /// that opens its own components, or a dispatched-on type (`GenericArray<u8, U32>`) for a
    /// `UseDelegate` / `UseInputDelegate` table.
    pub key: String,
    /// The provider table that lacks the entry, e.g. `CommonProvider` or
    /// `ToTokioAsyncReadHandlers`.
    pub table: String,
    /// The abstract type that the key binds, which a message names in place of the key. `None` for
    /// any other key, and for the key of a type without a short name.
    pub abstract_type: Option<UnboundType>,
}

/// A namespace redirect whose target path has no delegate entry in the context. A
/// `RedirectLookup<Ctx, Path>` provider resolves a component by forwarding the lookup to `Path`
/// inside `Ctx`'s wiring (through the namespace lookup trait every joined namespace supplies),
/// but nothing (no direct entry, no namespace default, no `#[default_impl]`) terminates that
/// path with a provider, so the redirect resolves to nothing. Parallel to
/// [`MissingWiring`], but keyed by a redirect *path* rather than a bare component marker:
/// the fix is to add a wiring entry for the path (on the context, or in the namespace it
/// joins).
#[derive(Debug, Clone, PartialEq, Eq, Hash, HasField)]
pub struct MissingRedirectWiring {
    /// The redirect path with no terminating entry, e.g.
    /// `Path!(@app.finance.types.QuantityTypeProviderComponent)` (resugared from its `PathCons`
    /// spine when the emitter post-processes the note).
    pub path: String,
    /// The context the lookup is forwarded inside, e.g. `MockApp`: the table that carries no
    /// delegate entry for the path.
    pub context: String,
    /// The abstract type that the path leads to, which a message names in place of the path. `None`
    /// for any other path, and for a type that no `type` statement can bind here.
    pub abstract_type: Option<UnboundType>,
    /// What a `help` names. It is not part of the leaf's identity.
    pub fix: MissingRedirectWiringFix,
}
