//! The names of CGP's macros, and the names their expansions generate.

/// The name of the `check_components!` macro. An `E0428` arrives from name resolution, before any
/// query can read the crate a macro comes from, so its expansion is recognized by this name, the
/// last segment of the path the call was written with.
pub const CHECK_COMPONENTS_MACRO: &str = "check_components";

/// The name of the `delegate_and_check_components!` macro, recognized like
/// [`CHECK_COMPONENTS_MACRO`]; its check entries write their parameters in `#[check_params(…)]`.
pub const DELEGATE_AND_CHECK_COMPONENTS_MACRO: &str = "delegate_and_check_components";

/// The prefix `check_components!` puts before the last segment of the context's path to name the
/// check trait it derives, when no `#[check_trait(...)]` gives one.
pub const CHECK_COMPONENTS_TRAIT_PREFIX: &str = "__Check";

/// The prefix `delegate_and_check_components!` puts before the last segment of the context's path
/// to name the check trait it derives, like [`CHECK_COMPONENTS_TRAIT_PREFIX`].
pub const DELEGATE_AND_CHECK_COMPONENTS_TRAIT_PREFIX: &str = "__CanUse";

/// The prefix of the CGP macros whose expansions register into a namespace (`cgp_component`,
/// `cgp_impl`), read together with [`CGP_MACRO_CRATE`](super::CGP_MACRO_CRATE) on the macro's
/// definition.
pub const CGP_MACRO_NAME_PREFIX: &str = "cgp_";

/// The attribute macro that lowers a function into a blanket trait impl.
pub const CGP_FN_MACRO: &str = "cgp_fn";

/// The attribute macro that lowers a provider written in consumer form into a provider impl.
pub const CGP_IMPL_MACRO: &str = "cgp_impl";

/// The attribute macro that lowers an inline module's functions into one blanket trait impl.
pub const CGP_MODULE_MACRO: &str = "cgp_module";

/// What `#[cgp_module]` puts before the name of a struct or an enum to name the hidden item that it
/// writes in its place, as `__Amount` for `Amount`. The name itself goes to an alias of that item.
pub const MODULE_TYPE_HIDDEN_PREFIX: &str = "__";

/// The attribute macro that lowers a function chaining builder steps into a composite step's
/// blanket impl, bounded by the steps its `#[use_builder]` chains declare.
pub const CGP_BUILDER_MACRO: &str = "cgp_builder";

/// The attribute macro that implements a trait for every extensible enum, by a call on the payload
/// of the current variant.
pub const CGP_AUTO_DISPATCH_MACRO: &str = "cgp_auto_dispatch";

/// The generic parameter `cgp`'s macros end an `@`-path key or redirect target with, the open
/// "rest of the path" a lookup's appended parameters slot into. The programmer never writes it,
/// so a rendered path leaves it out.
pub const WILDCARD_PARAM: &str = "__Wildcard__";

/// The reserved generic parameter `#[cgp_impl]` inserts as the leading context of the provider impl
/// it generates. Its presence is the fingerprint of a macro-generated inside-out impl, telling it
/// apart from a legitimate hand-written direct consumer-trait impl (`impl CanGreet for Person`).
pub const CGP_IMPL_CONTEXT_PARAM: &str = "__Context__";

/// The name that `#[cgp_impl]` gives the first argument of a provider's method, in place of the
/// receiver that the program writes.
pub const CGP_IMPL_CONTEXT_ARGUMENT: &str = "__context__";

/// The reserved generic parameter of the lookup trait `cgp_namespace!` defines, the table a lookup
/// runs in. The impls `cgp_namespace!` writes for its own entries are generic over it, where a
/// `#[default_impl]` or `#[prefix]` registration names its table `__Components__`.
pub const NAMESPACE_TABLE_PARAM: &str = "__Table__";

/// The prefix of the name of each method's walk that `#[derive_dispatch]` and
/// `#[cgp_auto_dispatch]` generate, `__CgpDispatchWalk__{Trait}__{method}`, a contract with `cgp`'s
/// dispatch module.
pub const DISPATCH_WALK_PREFIX: &str = "__CgpDispatchWalk__";

/// The macro that writes a namespace.
pub const CGP_NAMESPACE_MACRO: &str = "cgp_namespace";
