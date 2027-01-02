//! The facts that causes in what a component is wired to carry beside their identity, most of them
//! for their `help`s.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_wiring::TypeStatement;

/// What a [`NotAProvider`](crate::NotAProvider) is known by beside its identity: what a `help`
/// names, and the impls that a report of their own may be on.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct NotAProviderFix {
    /// The adapter types that make the wired type a provider of the slot's trait, each confirmed by
    /// the solver (`WithProvider<ReadName>` for a hand-written getter).
    pub adapters: Vec<Adapter>,
    /// The `type` statement that serves in place of the entry, where CGP's `UseType` is the one
    /// adapter and the entry has the plain key of an abstract type.
    pub statement: Option<EntryStatement>,
    /// The other components the wired type is a provider of, each confirmed by the solver for the
    /// same context: the likely mix-up of a provider wired under the wrong key.
    pub provides: Vec<ProvidedComponent>,
    /// What serves the slot where the wired type is a CGP core provider that cannot.
    pub core: Option<CoreProviderHint>,
    /// Where the impls of the wired type stand whose headers name the consumer trait, so that the
    /// type provides nothing: one for each route to the cause, or none when a route has no such
    /// impl. No `help` names them. A failure with this cause restates the mistakes that the headers
    /// have reports for.
    pub misdirected_impls: Vec<ByteRange>,
}

/// An adapter type applied to a wired type, with the `use` path that its name needs when the
/// prelude does not export it. `Promote` comes from `cgp::extra::handler`, and `WithProvider` from
/// `cgp::core::component`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Adapter {
    /// The adapter applied to the wired type, e.g. `Promote<Double>`.
    pub ty: String,
    /// The path a `use` imports the adapter by, or `None` when the prelude exports it or no public
    /// path is found.
    pub import: Option<String>,
}

/// A `type` statement that binds what an entry wires as a provider.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EntryStatement {
    /// The statement, by the short name of the entry's key.
    pub statement: TypeStatement,
    /// The type that it binds, which the entry wires, e.g. `f64`.
    pub ty: String,
}

/// A component a wired type provides.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProvidedComponent {
    /// The component's provider trait, e.g. `Farewell`.
    pub provider_trait: String,
    /// The component's marker, the key to wire it under, e.g. `FarewellComponent`.
    pub component: String,
}

/// What serves a slot a CGP core provider cannot.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CoreProviderHint {
    /// `UseField` is wired for a multi-method getter, which has no `UseField` impl; `UseFields`
    /// serves it.
    UseFields,
    /// `UseDelegate` is wired for a component that does not declare `#[derive_delegate]`; an `open`
    /// statement dispatches on the component's parameters without it. `component` is the key to
    /// open, and `params` the names of the parameters the entries' paths end in.
    OpenDispatch {
        /// The component marker to open.
        component: String,
        /// The names of the component's parameters, one path segment each.
        params: Vec<String>,
    },
    /// `UseDispatch` is wired for a component that does not declare `#[derive_dispatch]`, which
    /// implements the provider trait for `UseDispatch`.
    DeriveDispatch {
        /// The component's consumer trait, which takes the attribute, e.g. `CanEncode`.
        consumer: String,
    },
    /// `UseDyn<Tag>` is wired for a component that does not declare `#[derive_dyn]`, which
    /// implements the provider trait for `UseDyn`.
    DeriveDyn {
        /// The component's consumer trait, which takes the attribute, e.g. `CanGreet`.
        consumer: String,
    },
}
