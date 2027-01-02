//! Why a preflight stops the check, and how each reason is worded.

use cgp::prelude::*;

use crate::launch::driver_path::{DriverLocation, DriverOrigin};
use crate::launch::sysroot::format_stderr;
use crate::report::{INSTALL_RUSTUP_HELP, RUN_SETUP_HELP};
use crate::toolchain::{HasToolchainErrorType, ToolchainError};

/// A reason the preflight stops the check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PreflightFailure {
    /// `rustup` is not on `PATH`, so the toolchain can be neither queried nor installed.
    RustupMissing,
    /// rustup could not run the toolchain's `rustc`, usually because it is not installed.
    ToolchainUnavailable {
        /// rustup's stderr, which says why.
        stderr: String,
    },
    /// The driver process could not be started at all.
    DriverDidNotStart {
        /// The operating system's error for the failed start.
        error: String,
    },
    /// The driver started but failed, usually because the loader could not find the
    /// `librustc_driver` it was built against.
    DriverDidNotRun {
        /// The driver's stderr, which usually holds the loader's message.
        stderr: String,
    },
    /// The driver's `--version` output is not the shape this front-end expects.
    UnparsableVersion,
    /// The driver is another release than the front-end.
    VersionMismatch {
        /// The version the driver reported.
        driver_version: String,
    },
    /// The driver was built by another compiler than the toolchain now provides.
    RustcMismatch {
        /// The `rustc --version` line the driver was built with.
        built_against: String,
        /// The `rustc --version` line of the toolchain the preflight queried.
        installed: String,
    },
}

/// The preflight failure a failed toolchain query stands for, or the error itself when it is
/// neither a missing rustup nor a query rustup refused (an unreadable answer, say), which has no
/// `setup` to suggest.
#[cgp_fn(CanJudgeToolchain)]
#[handle_error]
#[use_type(HasToolchainErrorType.{open ToolchainError})]
pub fn toolchain_failure(error: ToolchainError) -> Result<PreflightFailure, Error> {
    match error {
        ToolchainError::RustupMissing => Ok(PreflightFailure::RustupMissing),
        ToolchainError::QueryFailed { stderr } => {
            Ok(PreflightFailure::ToolchainUnavailable { stderr })
        }
        ToolchainError::Other(error) => Err(error),
    }
}

/// The message for a preflight `failure`. `toolchain` is the toolchain the preflight queried,
/// `driver` the driver it ran, and `frontend_version` this front-end's version; see
/// `cgp-knowledge-base/cargo-cgp/implementation/distribution/provisioning.md`.
pub fn failure_message(
    failure: &PreflightFailure,
    toolchain: &str,
    driver: &DriverLocation,
    frontend_version: &str,
) -> String {
    let run_setup = format!("\n\n{RUN_SETUP_HELP}");
    // `setup` installs a driver, but one from the override would still be the one that runs.
    let setup = match driver.origin {
        DriverOrigin::Override => "",
        _ => run_setup.as_str(),
    };
    let driver = driver.describe();

    match failure {
        PreflightFailure::RustupMissing => format!(
            "rustup was not found on PATH, and cargo-cgp installs and selects its toolchain \
             `{toolchain}` through rustup\n\n{INSTALL_RUSTUP_HELP}"
        ),
        PreflightFailure::ToolchainUnavailable { stderr } => format!(
            "toolchain `{toolchain}` is not available{}{run_setup}",
            format_stderr(stderr.as_bytes())
        ),
        PreflightFailure::DriverDidNotStart { error } => {
            format!("failed to run {driver}: {error}{setup}")
        }
        PreflightFailure::DriverDidNotRun { stderr } => format!(
            "{driver} could not run under toolchain `{toolchain}` (it was likely built against a \
             different nightly){}{setup}",
            format_stderr(stderr.as_bytes())
        ),
        PreflightFailure::UnparsableVersion => {
            format!("could not parse the `--version` output of {driver}{setup}")
        }
        PreflightFailure::VersionMismatch { driver_version } => format!(
            "{driver} is version {driver_version}, but this cargo-cgp is {frontend_version} \
             (the two are out of lockstep){setup}"
        ),
        PreflightFailure::RustcMismatch {
            built_against,
            installed,
        } => format!(
            "{driver} was built against `{built_against}`, but toolchain `{toolchain}` provides \
             `{installed}`{setup}"
        ),
    }
}
