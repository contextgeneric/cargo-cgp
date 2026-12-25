//! The `cgp-log-extra` crate, its log value trait, and what a `#[handle_log]` macro writes for a
//! call.

/// The crate that defines the value trait of a log call's fields, [`LOG_VALUE_TRAIT`].
pub const CGP_LOG_EXTRA_CRATE: &str = "cgp_log_extra";

/// The trait (defined by [`CGP_LOG_EXTRA_CRATE`]) that every field of a `#[handle_log]` macro's
/// call must implement, which the expansion casts each field's value to as `&dyn LogValue`.
pub const LOG_VALUE_TRAIT: &str = "LogValue";

/// The prefix of the binding that a `#[handle_log]` macro's expansion gives the value of its field
/// at each position, followed by the position, as `__cgp_log_value_0`.
pub const LOG_VALUE_BINDING_PREFIX: &str = "__cgp_log_value_";

/// The const that a `#[handle_log]` macro's expansion declares with the keys of its fields, in
/// their positions.
pub const LOG_KEYS_CONST: &str = "__CGP_LOG_KEYS";
