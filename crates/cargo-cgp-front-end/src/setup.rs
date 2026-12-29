//! `cargo cgp setup`: provisioning the pinned toolchain and the driver, the one command that
//! mutates; see `cgp-knowledge-base/cargo-cgp/implementation/distribution/provisioning.md`.

use std::ffi::OsString;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use cgp::prelude::*;

use crate::config::{DRIVER_BIN, DRIVER_CRATE, RUSTUP_TOOLCHAIN_ENV, TOOL_VERSION};
use crate::effect::{
    CanLocateSelf, CanReadEnv, CanRunProcess, CanTellUser, OutputMode, ProcessRequest,
};
use crate::launch::{CanLocateDriver, CanRunPreflight, DriverOrigin, driver_file_name};
use crate::report::{INSTALL_RUSTUP_HELP, status, warning};
use crate::toolchain::CanReadPinnedToolchain;

/// Install the pinned toolchain and the matching driver. Returns the exit code to
/// propagate (0 on success). Progress streams to the terminal, since both steps can take a
/// while.
#[cgp_fn(CanRunSetup)]
#[handle_error]
#[uses(
    CanReadPinnedToolchain,
    CanInstallToolchain,
    CanInstallDriver,
    CanTellUser
)]
pub fn run_setup(&self) -> Result<i32, Error> {
    let toolchain = self.pinned_toolchain();

    self.print_message(&status(
        "Installing",
        &format!("toolchain `{toolchain}` with rustc-dev and llvm-tools"),
    ));
    self.install_toolchain(&toolchain)?;

    self.print_message(&status(
        "Installing",
        &format!("{DRIVER_CRATE} {TOOL_VERSION} under `{toolchain}`"),
    ));
    self.install_driver(&toolchain)?;

    self.print_message(&status("Finished", "setup"));
    Ok(0)
}

/// Install the toolchain with the components the driver needs, via rustup. Idempotent:
/// rustup makes it a no-op when the toolchain and components are already present.
#[cgp_fn(CanInstallToolchain)]
#[handle_error]
#[uses(CanRunProcess)]
pub fn install_toolchain(&self, toolchain: &str) -> Result<(), Error> {
    let request = ProcessRequest::new("rustup")
        .args(["toolchain", "install", toolchain])
        .args(["-c", "rustc-dev", "-c", "llvm-tools"]);
    let output = match self.run_process(&request, OutputMode::PassThrough) {
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Err(raise_error!(
                "rustup was not found on PATH, and `cargo cgp setup` installs the toolchain \
                 `{toolchain}` through rustup\n\n{INSTALL_RUSTUP_HELP}"
            ));
        }
        started => {
            started.raise_and_wrap_error::<io::Error>("failed to run `rustup toolchain install`")?
        }
    };

    if !output.success {
        return Err(raise_error!(
            "`rustup toolchain install {toolchain}` failed ({})",
            output.status
        ));
    }
    Ok(())
}

/// Build and install the driver under `toolchain`, at the front-end's own version, next to
/// the front-end. `cargo install` does nothing and succeeds when that exact version is installed,
/// whatever compiler built it, so a driver that the preflight refuses is replaced by force.
///
/// Precondition: `toolchain` is installed, since the driver is judged under it.
#[cgp_fn(CanInstallDriver)]
#[handle_error]
#[uses(CanChooseInstallRoot, CanJudgeInstalledDriver, CanRunProcess)]
pub fn install_driver(&self, toolchain: &str) -> Result<(), Error> {
    let root = self.install_root();
    let replace = self.has_refused_driver(root.as_deref(), toolchain);
    let request = ProcessRequest::new("cargo")
        .env(RUSTUP_TOOLCHAIN_ENV, toolchain)
        .args(driver_install_args(TOOL_VERSION, root.as_deref(), replace));
    let output = self
        .run_process(&request, OutputMode::PassThrough)
        .raise_and_wrap_error::<io::Error>(
            "failed to run `cargo install` for the driver (is cargo on PATH?)",
        )?;

    if !output.success {
        return Err(raise_error!(
            "installing {DRIVER_CRATE} {TOOL_VERSION} failed ({})",
            output.status
        ));
    }
    Ok(())
}

/// The `cargo install` arguments that install the driver at `version`, into `root` when one is
/// given, and over a driver of the same version when `replace` says so. `--locked` builds the
/// published lockfile, the dependency versions the release was tested with, instead of
/// re-resolving to the newest compatible ones.
pub fn driver_install_args(version: &str, root: Option<&Path>, replace: bool) -> Vec<OsString> {
    let mut args: Vec<OsString> = ["install", DRIVER_CRATE, "--version", version, "--locked"]
        .into_iter()
        .map(OsString::from)
        .collect();
    if let Some(root) = root {
        args.push("--root".into());
        args.push(root.into());
    }
    if replace {
        args.push("--force".into());
    }
    args
}

/// Whether the driver that an install into `root` would leave in place is one that the preflight
/// refuses under `toolchain`. Without a root, cargo chooses the place, so this judges the driver
/// that a check finds on `PATH`. No driver at all is nothing to replace.
#[cgp_fn(CanJudgeInstalledDriver)]
#[uses(CanLocateDriver, CanReadEnv, CanRunPreflight)]
pub fn has_refused_driver(&self, root: Option<&Path>, toolchain: &str) -> bool {
    let bin = root.map(|root| root.join("bin"));
    let path_var = match bin {
        Some(_) => None,
        None => self.env_var("PATH"),
    };
    let driver = self.locate_driver(
        None,
        bin.as_deref(),
        path_var.as_deref(),
        &driver_file_name(DRIVER_BIN),
    );
    driver.origin != DriverOrigin::Missing && self.run_preflight(&driver, toolchain).is_err()
}

/// The `--root` for `cargo install` so the driver lands *next to* the front-end, since the
/// sibling lookup expects them together. `cargo install` places binaries in `<root>/bin`,
/// so when the front-end sits in a `bin` directory (the usual `~/.cargo/bin/cargo-cgp`) the
/// root is that directory's parent. When it sits elsewhere, we return `None` and let cargo
/// use its default root, warning the user, rather than guessing a wrong location.
#[cgp_fn(CanChooseInstallRoot)]
#[uses(CanLocateSelf, CanTellUser)]
pub fn install_root(&self) -> Option<PathBuf> {
    let current = self.current_exe().ok()?;
    let dir = current.parent()?;
    if dir.file_name().is_some_and(|name| name == "bin") {
        return dir.parent().map(PathBuf::from);
    }
    self.print_message(&warning(&format!(
        "cargo-cgp is not in a `bin` directory ({}); installing the driver to cargo's \
         default location instead of beside it",
        dir.display()
    )));
    None
}
