//! Building the request for the wrapped cargo that both diagnostic subcommands run.

use cargo_cgp_handshake::{NO_MANAGE_ENV, SYSROOT_ENV};
use cgp::prelude::*;

use crate::config::{DRIVER_BIN, RUSTUP_TOOLCHAIN_ENV, WORKSPACE_WRAPPER_ENV};
use crate::effect::{CanReadEnv, CanReadEnvText, CanTellUser, ProcessRequest};
use crate::launch::driver_path::CanFindDriver;
use crate::launch::dylib::{CanExtendDylibPath, DYLIB_PATH_VAR};
use crate::launch::invocation::cargo_invocation;
use crate::launch::preflight::CanRunPreflight;
use crate::launch::sysroot::CanFindSysroot;
use crate::launch::target_dir::CanChooseTargetDir;
use crate::launch::workspace_wrapper::workspace_wrapper_warning;
use crate::toolchain::CanReadPinnedToolchain;

/// Build the request for `cargo <subcommand>` with the driver wired in as the workspace rustc
/// wrapper, managing the toolchain unless [`NO_MANAGE_ENV`] is set; see
/// `cgp-knowledge-base/cargo-cgp/implementation/executable-structure.md`.
#[cgp_fn(CanWrapCargo)]
#[handle_error]
#[uses(
    CanFindDriver,
    CanFindSysroot,
    CanReadPinnedToolchain,
    CanRunPreflight,
    CanChooseTargetDir,
    CanExtendDylibPath,
    CanReadEnv,
    CanReadEnvText,
    CanTellUser
)]
pub fn wrapped_cargo(
    &self,
    subcommand: &str,
    forwarded_args: &[String],
    tool_cargo_args: &[String],
    tool_rustc_args: &[String],
) -> Result<ProcessRequest, Error> {
    let managed = self.env_var(NO_MANAGE_ENV).is_none();
    let driver = self.driver_path(DRIVER_BIN)?;

    // Resolve the sysroot and, when managing, the toolchain to force. The preflight
    // discovers the pinned sysroot as it verifies the driver, so we reuse it.
    let (sysroot, toolchain) = if managed {
        let toolchain = self.pinned_toolchain();
        let sysroot = self.run_preflight(&driver, &toolchain)?;
        (sysroot, Some(toolchain))
    } else {
        let rustc = self.env_text_or("RUSTC", "rustc");
        (self.sysroot(&rustc, None)?, None)
    };

    // Route only workspace crates through the driver (dependencies keep using plain
    // rustc), exactly as `cargo clippy` does with `clippy-driver`. A wrapper of the user's own in
    // the same variable cannot run as well, so the user is told.
    if let Some(warning) =
        workspace_wrapper_warning(self.env_var(WORKSPACE_WRAPPER_ENV).as_deref(), &driver.path)
    {
        self.print_message(&warning);
    }
    let mut request = ProcessRequest::new("cargo")
        .env(WORKSPACE_WRAPPER_ENV, &driver.path)
        .env(SYSROOT_ENV, &sysroot)
        .env(
            DYLIB_PATH_VAR,
            self.extended_dylib_path(&sysroot.join("lib"))?,
        );

    // Force the pinned nightly so the whole build runs under the compiler the driver
    // embeds, whatever the project pins. Skipped in unmanaged mode.
    if let Some(toolchain) = &toolchain {
        request = request.env(RUSTUP_TOOLCHAIN_ENV, toolchain);
    }

    // Build into an isolated target directory so the run never contends with the project's
    // own builds (or Rust Analyzer's), unless the caller chose a directory. This comes after the
    // toolchain is forced, because the directory query runs under the same toolchain.
    let target_dir = self.default_target_dir(&request, forwarded_args);
    Ok(request.args(cargo_invocation(
        subcommand,
        forwarded_args,
        tool_cargo_args,
        target_dir.as_deref(),
        tool_rustc_args,
    )))
}
