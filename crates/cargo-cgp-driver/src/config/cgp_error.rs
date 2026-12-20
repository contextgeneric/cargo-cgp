//! The `cgp-error` crate and the error raiser's names the resolver anchors to.

/// The crate that defines CGP's error components: `CanRaiseError` with its provider trait
/// [`ERROR_RAISER_TRAIT`] and component key [`ERROR_RAISER_COMPONENT`].
pub const CGP_ERROR_CRATE: &str = "cgp_error";

/// The provider trait of `CanRaiseError` (defined by [`CGP_ERROR_CRATE`]), whose providers raise
/// a source error into the context's abstract error.
pub const ERROR_RAISER_TRAIT: &str = "ErrorRaiser";

/// The component key of `CanRaiseError` (defined by [`CGP_ERROR_CRATE`]), under which a context
/// wires its error raiser.
pub const ERROR_RAISER_COMPONENT: &str = "ErrorRaiserComponent";
