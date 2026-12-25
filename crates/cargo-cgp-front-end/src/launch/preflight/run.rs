//! Gathering the facts a preflight decides on.

use std::path::PathBuf;

use cargo_cgp_handshake::SYSROOT_ENV;
use cgp::prelude::*;

use crate::config::{RUSTUP_TOOLCHAIN_ENV, TOOL_VERSION};
use crate::effect::{CanRunProcess, OutputMode, ProcessRequest};
use crate::launch::driver_path::DriverLocation;
use crate::launch::dylib::{CanExtendDylibPath, DYLIB_PATH_VAR};
use crate::launch::preflight::{
    CanJudgeToolchain, PreflightFailure, failure_message, judge_driver_answer,
};
use crate::launch::sysroot::CanFindSysroot;
use crate::toolchain::CanReadRustcVersion;

/// Run the preflight and, on success, return the discovered pinned sysroot (so the caller
/// reuses it rather than discovering it again). `driver` is the located driver and `toolchain`
/// the effective pinned toolchain. A [`PreflightFailure`] is an error worded by
/// [`failure_message`], and any other failure, such as of the sysroot query, keeps its own message.
#[cgp_fn(CanRunPreflight)]
#[handle_error]
#[uses(
    CanReadRustcVersion,
    CanJudgeToolchain,
    CanFindSysroot,
    CanExtendDylibPath,
    CanRunProcess
)]
pub fn run_preflight(&self, driver: &DriverLocation, toolchain: &str) -> Result<PathBuf, Error> {
    let fail = |failure: PreflightFailure| {
        raise_error!(
            "{}",
            failure_message(&failure, toolchain, driver, TOOL_VERSION)
        )
    };

    // Is the pinned toolchain installed? Doing this first tells a missing toolchain apart
    // from a bad driver, and yields the compiler identity to compare the driver against.
    let installed_rustc = match self.rustc_version(toolchain) {
        Ok(version) => version,
        Err(error) => return Err(Self::toolchain_failure(error).map_or_else(|error| error, fail)),
    };

    // The sysroot the check will force, also used as the driver's dylib search path below.
    let sysroot = self.sysroot("rustc", Some(toolchain))?;

    // Does the driver run and match? Running `--version` under the check's own environment
    // is both a load test (a driver built against another nightly cannot find its
    // `librustc_driver` here and fails to launch) and a version handshake.
    let request = ProcessRequest::new(&driver.path)
        .env(RUSTUP_TOOLCHAIN_ENV, toolchain)
        .env(SYSROOT_ENV, &sysroot)
        .env(
            DYLIB_PATH_VAR,
            self.extended_dylib_path(&sysroot.join("lib"))?,
        )
        .args(["--version"]);

    let output = self
        .run_process(&request, OutputMode::Capture)
        .map_err(|error| {
            fail(PreflightFailure::DriverDidNotStart {
                error: error.to_string(),
            })
        })?;

    judge_driver_answer(
        output.success,
        &output.stdout,
        &output.stderr,
        TOOL_VERSION,
        &installed_rustc,
    )
    .map_err(fail)?;

    Ok(sysroot)
}
