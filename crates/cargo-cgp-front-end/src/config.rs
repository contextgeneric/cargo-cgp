//! The well-known names the front-end cannot avoid hardcoding, kept in one place so the functions
//! that use them take them as parameters, as `AGENTS.md`'s code organization asks. The names that
//! the driver shares are in `cargo-cgp-handshake`.

/// The name cargo passes as the first argument when the binary is invoked as
/// `cargo cgp <...>`. Cargo runs `cargo-cgp cgp <...>`, so the leading `cgp` is
/// stripped by [`crate::args::strip_subcommand`] to make the same entrypoint work
/// when the binary is run directly as `cargo-cgp <...>`.
pub const CARGO_SUBCOMMAND: &str = "cgp";

/// Executable name of the rustc wrapper cargo-cgp launches. The driver is expected to
/// sit next to the `cargo-cgp` binary in the same directory (see
/// [`crate::launch::CanFindDriver`]).
pub const DRIVER_BIN: &str = "cargo-cgp-driver";

/// The exact nightly the driver is welded to, baked in from the workspace
/// `rust-toolchain.toml` by `build.rs`. `cargo cgp check` forces this toolchain for the
/// wrapped compilation, and `setup`/`update` install and build against it. It can be
/// overridden at runtime with `TOOLCHAIN_ENV`, which `CanReadPinnedToolchain` reads.
pub const PINNED_TOOLCHAIN: &str = env!("CARGO_CGP_PINNED_TOOLCHAIN");

/// The rustup environment variable that selects a toolchain. cargo-cgp sets it to the
/// pinned nightly on the wrapped `cargo check` so the sysroot and `librustc_driver` match
/// the compiler the driver embeds; it outranks a project's `rust-toolchain.toml`.
pub const RUSTUP_TOOLCHAIN_ENV: &str = "RUSTUP_TOOLCHAIN";

/// The environment variable that names the compiler cargo runs. An unmanaged run takes its sysroot
/// from that compiler. A managed one and `setup` set it, so that the pinned toolchain's runs.
pub const RUSTC_ENV: &str = "RUSTC";

/// Escape hatch: an explicit path to the driver executable, bypassing the sibling lookup, for a
/// driver installed somewhere the lookup does not search.
pub const DRIVER_ENV: &str = "CARGO_CGP_DRIVER";

/// Escape hatch: overrides [`PINNED_TOOLCHAIN`] at runtime, for testing a toolchain bump before the
/// constant changes. The preflight compares the driver with this toolchain, so the driver must be
/// built under it, as `setup` with the same override does.
/// [`NO_MANAGE_ENV`](cargo_cgp_handshake::NO_MANAGE_ENV) makes it have no effect on `check`, since
/// an unmanaged run forces no toolchain.
pub const TOOLCHAIN_ENV: &str = "CARGO_CGP_TOOLCHAIN";

/// The subdirectory of the project's own target directory that `cargo cgp check` and `expand`
/// build into, so `target/cgp` beside the normal `target/debug`, or `<dir>/cgp` under a
/// `CARGO_TARGET_DIR` or configured `build.target-dir`. A directory of its own keeps the check from
/// waiting on the lock cargo holds on a target directory while it builds there, as the project's
/// normal builds and Rust Analyzer do. Cargo locks a configured `build.build-dir` in the same way,
/// so the check gets the same subdirectory of that one. Only an explicit `--target-dir` replaces
/// them.
pub const CHECK_TARGET_SUBDIR: &str = "cgp";

/// The fallback target directory, relative to the working directory, for when cargo cannot report
/// the project's target directory (no package here, or a broken manifest). The wrapped command
/// then fails on the same problem, so this path is rarely built into.
pub const CHECK_TARGET_DIR: &str = "target/cgp";

/// The crate name of the driver on crates.io, installed by `setup` at the front-end's own
/// version to keep the pair in lockstep.
pub const DRIVER_CRATE: &str = "cargo-cgp-driver";

/// The name on crates.io of the crate with the front-end's binary, which `update` reinstalls.
pub const FRONTEND_CRATE: &str = "cargo-cgp";

/// This front-end's own version, from Cargo, which every crate of the tool takes from the
/// workspace. The preflight requires the driver to report the identical version, and `setup`
/// installs the driver at this version.
pub const TOOL_VERSION: &str = env!("CARGO_PKG_VERSION");

/// The environment variable through which cargo runs a wrapper for each workspace crate, and
/// through which the front-end installs its driver.
pub const WORKSPACE_WRAPPER_ENV: &str = "RUSTC_WORKSPACE_WRAPPER";

/// The flag that names one module or item to expand.
pub const ITEM_FLAG: &str = "--item";
