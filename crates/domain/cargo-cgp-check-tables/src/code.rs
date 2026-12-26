//! The codes of the mistakes in a check table. See `cgp-knowledge-base/cargo-cgp/error-code.md`.

/// `CGP-E015`: the check of an entry conflicts with another impl of its check trait: its own
/// repeat, the check of an entry that overlaps it, that of a provider which
/// `#[check_providers(...)]` names again, or an impl that the program writes. The table is of
/// `check_components!` or `delegate_and_check_components!`. Stamped on the `E0119` between the two.
pub const DUPLICATE_CHECK: &str = "CGP-E015";

/// `CGP-E016`: two check tables in one module, written with `check_components!` or
/// `delegate_and_check_components!`, generate check traits of one name.
/// Stamped on the `E0428` the second definition produces.
pub const DUPLICATE_CHECK_TRAIT: &str = "CGP-E016";

/// `CGP-E060`: a check entry names no parameters for a component that takes some, so it checks the
/// component at the unit parameters `()`. The Rust code stays `E0277`.
pub const CHECK_AT_UNIT_PARAMETERS: &str = "CGP-E060";

/// `CGP-E062`: a check entry names a type that is no component's key. The Rust code stays `E0277`.
pub const CHECK_OF_NON_COMPONENT: &str = "CGP-E062";

// `CGP-E061` is reserved and unused: `#[cgp_auto_dispatch]` names each method's walk after its
// trait and the method, so two dispatch traits in one module may share a method name. Do not
// reuse the code.
