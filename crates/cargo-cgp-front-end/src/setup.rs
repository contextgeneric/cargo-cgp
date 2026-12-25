//! `cargo cgp setup`: provisioning the pinned toolchain and the driver, the one command that
//! mutates; see `cgp-knowledge-base/cargo-cgp/implementation/distribution/provisioning.md`.

use std::ffi::OsString;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use anyhow::{Context, bail};
use cgp::prelude::*;

use crate::config::{DRIVER_CRATE, RUSTUP_TOOLCHAIN_ENV, TOOL_VERSION};
use crate::effect::{CanLocateSelf, CanRunProcess, OutputMode, ProcessRequest};
use crate::report::{INSTALL_RUSTUP_HELP, status, warning};
use crate::toolchain::CanReadPinnedToolchain;

/// Install the pinned toolchain and the matching driver. Returns the exit code to
/// propagate (0 on success). Progress streams to the terminal, since both steps can take a
/// while.
#[cgp_fn(CanRunSetup)]
#[uses(CanReadPinnedToolchain, CanInstallToolchain, CanInstallDriver)]
pub fn run_setup(&self) -> anyhow::Result<i32> {
    let toolchain = self.pinned_toolchain();

    eprintln!(
        "{}",
        status(
            "Installing",
            &format!("toolchain `{toolchain}` with rustc-dev and llvm-tools")
        )
    );
    self.install_toolchain(&toolchain)?;

    eprintln!(
        "{}",
        status(
            "Installing",
            &format!("{DRIVER_CRATE} {TOOL_VERSION} under `{toolchain}`")
        )
    );
    self.install_driver(&toolchain)?;

    eprintln!("{}", status("Finished", "setup"));
    Ok(0)
}

/// Install the toolchain with the components the driver needs, via rustup. Idempotent:
/// rustup makes it a no-op when the toolchain and components are already present.
#[cgp_fn(CanInstallToolchain)]
#[uses(CanRunProcess)]
pub fn install_toolchain(&self, toolchain: &str) -> anyhow::Result<()> {
    let request = ProcessRequest::new("rustup")
        .args(["toolchain", "install", toolchain])
        .args(["-c", "rustc-dev", "-c", "llvm-tools"]);
    let output = self
        .run_process(&request, OutputMode::PassThrough)
        .map_err(|e| {
            if e.kind() == ErrorKind::NotFound {
                anyhow::anyhow!(
                    "rustup was not found on PATH, and `cargo cgp setup` installs the toolchain \
                     `{toolchain}` through rustup\n\n{INSTALL_RUSTUP_HELP}"
                )
            } else {
                anyhow::Error::new(e).context("failed to run `rustup toolchain install`")
            }
        })?;

    if !output.success {
        bail!(
            "`rustup toolchain install {toolchain}` failed ({})",
            output.status
        );
    }
    Ok(())
}

/// Build and install the driver under `toolchain`, at the front-end's own version, next to
/// the front-end. `cargo install` is idempotent here: it exits successfully (a no-op) when
/// that exact version is already installed, and replaces an older one when it is not.
#[cgp_fn(CanInstallDriver)]
#[uses(CanChooseInstallRoot, CanRunProcess)]
pub fn install_driver(&self, toolchain: &str) -> anyhow::Result<()> {
    let root = self.install_root();
    let request = ProcessRequest::new("cargo")
        .env(RUSTUP_TOOLCHAIN_ENV, toolchain)
        .args(driver_install_args(TOOL_VERSION, root.as_deref()));
    let output = self
        .run_process(&request, OutputMode::PassThrough)
        .context("failed to run `cargo install` for the driver (is cargo on PATH?)")?;

    if !output.success {
        bail!(
            "installing {DRIVER_CRATE} {TOOL_VERSION} failed ({})",
            output.status
        );
    }
    Ok(())
}

/// The `cargo install` arguments that install the driver at `version`, into `root` when one is
/// given. `--locked` builds the published lockfile, the dependency versions the release was tested
/// with, instead of re-resolving to the newest compatible ones.
pub fn driver_install_args(version: &str, root: Option<&Path>) -> Vec<OsString> {
    let mut args: Vec<OsString> = ["install", DRIVER_CRATE, "--version", version, "--locked"]
        .into_iter()
        .map(OsString::from)
        .collect();
    if let Some(root) = root {
        args.push("--root".into());
        args.push(root.into());
    }
    args
}

/// The `--root` for `cargo install` so the driver lands *next to* the front-end, since the
/// sibling lookup expects them together. `cargo install` places binaries in `<root>/bin`,
/// so when the front-end sits in a `bin` directory (the usual `~/.cargo/bin/cargo-cgp`) the
/// root is that directory's parent. When it sits elsewhere, we return `None` and let cargo
/// use its default root, warning the user, rather than guessing a wrong location.
#[cgp_fn(CanChooseInstallRoot)]
#[uses(CanLocateSelf)]
pub fn install_root(&self) -> Option<PathBuf> {
    let current = self.current_exe().ok()?;
    let dir = current.parent()?;
    if dir.file_name().is_some_and(|name| name == "bin") {
        return dir.parent().map(PathBuf::from);
    }
    eprintln!(
        "{}",
        warning(&format!(
            "cargo-cgp is not in a `bin` directory ({}); installing the driver to cargo's \
             default location instead of beside it",
            dir.display()
        ))
    );
    None
}
