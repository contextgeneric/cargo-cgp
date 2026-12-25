//! The environment variables and flags that more than one of the tool's programs names; see
//! `cgp-knowledge-base/cargo-cgp/implementation/executable-structure.md`.

/// Environment variable through which the front end hands the active toolchain's sysroot to the
/// driver, which injects it as `--sysroot` when cargo does not pass one.
pub const SYSROOT_ENV: &str = "CARGO_CGP_SYSROOT";

/// The flag that puts the driver in expand mode with the path it writes the expansion to
/// (`--cgp-expand=<path>`). It is not a rustc flag, so the driver takes it out before the compiler
/// sees the arguments; see `cgp-knowledge-base/cargo-cgp/implementation/expand-command.md`.
pub const EXPAND_FLAG: &str = "--cgp-expand";

/// The flag that tells the driver which module or item to narrow the expansion to
/// (`--cgp-expand-item=<path>`), which the driver takes out as it does [`EXPAND_FLAG`].
pub const EXPAND_ITEM_FLAG: &str = "--cgp-expand-item";

/// Escape hatch: when set (to any value), `cargo cgp check` skips the preflight and the
/// toolchain forcing and trusts whatever driver and toolchain the environment provides.
/// The Nix package sets it, since Nix provides the toolchain, and so does the UI test harness,
/// which runs the binaries it builds under the toolchain `cargo test` selected.
pub const NO_MANAGE_ENV: &str = "CARGO_CGP_NO_MANAGE";
