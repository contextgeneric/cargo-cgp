//! The compiler flags the driver injects into every workspace-crate compilation.

/// The flag that turns on the next-generation trait solver, injected into every workspace-crate
/// compilation unless the invocation already sets `-Znext-solver`.
///
/// See `cgp-knowledge-base/cargo-cgp/implementation/driver/flags.md` for the cause it un-hides.
pub const NEXT_SOLVER_FLAG: &str = "-Znext-solver=globally";

/// The stable `--verbose` flag, injected into every workspace-crate compilation unless the
/// invocation already passes it, to stop the diagnostic machinery from *eliding* the parts of a
/// type it deems uninteresting.
///
/// See `cgp-knowledge-base/cargo-cgp/implementation/driver/flags.md` for the three elisions it
/// turns off.
pub const VERBOSE_FLAG: &str = "--verbose";

/// The short form of [`VERBOSE_FLAG`].
pub const VERBOSE_SHORT_FLAG: &str = "-v";

/// The rustc flag that sets the sysroot. We inject it (with the value from
/// [`SYSROOT_ENV`](cargo_cgp_handshake::SYSROOT_ENV)) only when cargo has not already passed one,
/// because rustc cannot infer a sysroot from the driver's out-of-tree location.
pub const SYSROOT_FLAG: &str = "--sysroot";
