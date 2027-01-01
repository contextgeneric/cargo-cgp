//! The `cgp-component` crate and the wiring traits and providers it defines.

/// The name of the crate that *defines* CGP's wiring traits (`IsProviderFor`,
/// `CanUseComponent`, `DelegateComponent`).
///
/// It is `cgp_component`, not `cgp`: the umbrella `cgp` crate only re-exports these traits
/// through its prelude, and a `pub use` mints no new `DefId`, so the `DefId` the trait solver
/// resolves always belongs to `cgp_component`. The diagnostic-renaming transform checks a
/// candidate `IsProviderFor`'s defining crate against this name before trusting it, so a
/// trait merely *spelled* `IsProviderFor` in some other crate cannot drive the rewrite.
pub const CGP_COMPONENT_CRATE: &str = "cgp_component";

/// The item name of the marker supertrait every CGP provider trait carries. Paired with
/// [`CGP_COMPONENT_CRATE`] to identify the real trait rather than a same-named impostor.
pub const IS_PROVIDER_FOR_TRAIT: &str = "IsProviderFor";

/// The item name of the check trait `check_components!` asserts on a context. Paired with
/// [`CGP_COMPONENT_CRATE`] (its defining crate) to identify the genuine trait: the anchor
/// the typed resolver keys on when it re-runs a check obligation.
pub const CAN_USE_COMPONENT_TRAIT: &str = "CanUseComponent";

/// The item name of the wiring-table trait. The resolver recognizes it, anchored to
/// [`CGP_COMPONENT_CRATE`], only to *drop* it from the rendered dependency chain: it is pure
/// wiring plumbing that carries no information a reader of the tree needs. It is also the trait
/// whose conflicting impls the decision on a wiring conflict is about.
pub const DELEGATE_COMPONENT_TRAIT: &str = "DelegateComponent";

/// The namespace (defined by [`CGP_COMPONENT_CRATE`]) where CGP's own components and most
/// programs' components register their paths through `#[prefix]`.
pub const DEFAULT_NAMESPACE_TRAIT: &str = "DefaultNamespace";

/// The suffix a component marker's default name ends with (`GreeterComponent`). A wiring key that
/// does not resolve and ends with it may be a consumer trait's name with the suffix appended.
pub const COMPONENT_MARKER_SUFFIX: &str = "Component";

/// The associated type of [`DELEGATE_COMPONENT_TRAIT`], and of every namespace lookup trait, that
/// names the provider an entry maps its key to.
pub const DELEGATE_ASSOC: &str = "Delegate";

/// The name of the `RedirectLookup` provider type (defined by [`CGP_COMPONENT_CRATE`]). The
/// decisions on wiring take an entry whose `Delegate` is a `RedirectLookup<Table, Path>` for a
/// *redirect* (from `open` or a namespace), and its `Path` (the second argument) tells the user
/// which redirected key to set.
pub const REDIRECT_LOOKUP_TYPE: &str = "RedirectLookup";

/// The dispatch provider a component wires per parameter value when it declares
/// `#[derive_delegate]`, defined by [`CGP_COMPONENT_CRATE`].
pub const USE_DELEGATE_TYPE: &str = "UseDelegate";

/// The provider (defined by [`CGP_COMPONENT_CRATE`]) for which `#[derive_dispatch]` implements a
/// component's provider trait. It sends an enum to the provider of its variant's payload.
pub const USE_DISPATCH_TYPE: &str = "UseDispatch";

/// The provider (defined by [`CGP_COMPONENT_CRATE`]) for which `#[derive_dyn]` implements a
/// component's provider trait. It calls the dyn value that a context's field holds.
pub const USE_DYN_TYPE: &str = "UseDyn";

/// The value form of a provider (defined by [`CGP_COMPONENT_CRATE`]), for which `#[derive_dyn]`
/// implements the dyn trait it generates.
pub const AS_DYN_TYPE: &str = "AsDyn";

/// The getter provider of a multi-method getter, which reads each method's field by the method's
/// name, defined by [`CGP_COMPONENT_CRATE`].
pub const USE_FIELDS_TYPE: &str = "UseFields";

/// The provider (defined by [`CGP_COMPONENT_CRATE`]) that implements a trait through the context's
/// own consumer impl, and the default inner getter of `cgp-field`'s owned getters.
pub const USE_CONTEXT_TYPE: &str = "UseContext";

/// The marker (defined by [`CGP_COMPONENT_CRATE`]) of the key of an abstract type, which
/// `#[cgp_type]` implements for each key that it declares. The `type` statement of a wiring table
/// needs it.
pub const IS_TYPE_COMPONENT_TRAIT: &str = "IsTypeComponent";

/// The type (defined by [`CGP_COMPONENT_CRATE`]) around the key in the bound that a `type`
/// statement writes. Its parameter needs [`IS_TYPE_COMPONENT_TRAIT`].
pub const TYPE_KEY_TYPE: &str = "TypeKey";

/// The end of the message that [`IS_TYPE_COMPONENT_TRAIT`] gives a type without it, after the type.
pub const NOT_A_TYPE_KEY_TEXT: &str = " is not the key of an abstract type";
