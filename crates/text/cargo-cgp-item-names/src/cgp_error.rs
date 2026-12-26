//! The `cgp-error` crate and the error traits it defines.

/// The crate that defines CGP's error components: `CanRaiseError` with its provider trait
/// [`ERROR_RAISER_TRAIT`] and component key [`ERROR_RAISER_COMPONENT`].
pub const CGP_ERROR_CRATE: &str = "cgp_error";

/// The provider trait of `CanRaiseError` (defined by [`CGP_ERROR_CRATE`]), whose providers raise
/// a source error into the context's abstract error.
pub const ERROR_RAISER_TRAIT: &str = "ErrorRaiser";

/// The component key of `CanRaiseError` (defined by [`CGP_ERROR_CRATE`]), under which a context
/// wires its error raiser.
pub const ERROR_RAISER_COMPONENT: &str = "ErrorRaiserComponent";

/// The trait (defined by [`CGP_ERROR_CRATE`]) whose `Error` is the context's abstract error type.
pub const HAS_ERROR_TYPE_TRAIT: &str = "HasErrorType";

/// The traits (defined by [`CGP_ERROR_CRATE`]) whose bound declares a source type for
/// `.raise_error()`.
pub const RAISE_TRAITS: [&str; 2] = [CAN_RAISE_ERROR_WITH_CONTEXT_TRAIT, CAN_RAISE_ERROR_TRAIT];

/// The one of [`RAISE_TRAITS`] whose function takes the context, for a call with a receiver.
pub const CAN_RAISE_ERROR_WITH_CONTEXT_TRAIT: &str = "CanRaiseErrorWithContext";

/// The one of [`RAISE_TRAITS`] for a call without a receiver.
pub const CAN_RAISE_ERROR_TRAIT: &str = "CanRaiseError";

/// The traits (defined by [`CGP_ERROR_CRATE`]) whose call `.wrap_error()` lowers to.
pub const WRAP_TRAITS: [&str; 2] = ["CanWrapErrorWithContext", "CanWrapError"];
