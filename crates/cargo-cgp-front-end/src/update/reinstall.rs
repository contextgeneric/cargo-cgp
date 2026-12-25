//! Reinstalling the front-end and handing off to its new `setup`.

use std::io;
use std::path::Path;

use cgp::prelude::*;

use crate::config::FRONTEND_CRATE;
use crate::effect::{CanRunProcess, OutputMode, ProcessRequest};

/// Reinstall the front-end from crates.io at exactly `version`. The version is named because a
/// bare `cargo install` picks the newest *stable* release, which is the wrong target for a
/// pre-release install moving to a newer pre-release. On Windows the running binary is locked
/// and this fails; we translate that into the manual commands the user can run from a shell
/// where `cargo-cgp` is not running.
#[cgp_fn(CanReinstallFrontEnd)]
#[handle_error]
#[uses(CanRunProcess)]
pub fn reinstall_frontend(&self, version: &str) -> Result<(), Error> {
    let request = ProcessRequest::new("cargo").args(frontend_install_args(version));
    let output = self
        .run_process(&request, OutputMode::PassThrough)
        .raise_and_wrap_error::<io::Error>("failed to run `cargo install` (is cargo on PATH?)")?;

    if !output.success {
        return Err(raise_error!(
            "`cargo install {FRONTEND_CRATE} --version {version} --locked` failed ({})\n\n\
             note: on Windows the running executable is locked and cannot be replaced in place\n\
             help: from a shell where cargo-cgp is not running, update by hand with:\n\
             \x20   cargo install {FRONTEND_CRATE} --version {version} --locked\n\
             \x20   cargo cgp setup",
            output.status
        ));
    }
    Ok(())
}

/// The `cargo install` arguments that install the front-end at `version`. `--locked` builds the
/// published lockfile, as `setup` does for the driver.
pub fn frontend_install_args(version: &str) -> Vec<String> {
    ["install", FRONTEND_CRATE, "--version", version, "--locked"]
        .map(str::to_owned)
        .to_vec()
}

/// Run the freshly installed front-end's `setup`. `exe` is the path the front-end was installed
/// at, read before the reinstall; the binary there is now the new version (cargo replaced the
/// file), so its `setup` knows the new pinned toolchain.
#[cgp_fn(CanRunNewSetup)]
#[handle_error]
#[uses(CanRunProcess)]
pub fn run_new_setup(&self, exe: &Path) -> Result<i32, Error> {
    let request = ProcessRequest::new(exe).args(["setup"]);
    let output = self
        .run_process(&request, OutputMode::PassThrough)
        .raise_and_wrap_error::<io::Error>("failed to run the updated `cargo cgp setup`")?;
    Ok(output.code)
}
