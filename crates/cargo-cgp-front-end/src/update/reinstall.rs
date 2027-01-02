//! Reinstalling the front-end and handing off to its new `setup`.

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

use cargo_cgp_handshake::NO_MANAGE_ENV;
use cgp::prelude::*;

use crate::config::FRONTEND_CRATE;
use crate::effect::{CanReadEnv, CanRunProcess, OutputMode, ProcessRequest};
use crate::install::{cargo_install_args, install_root_of};

/// The root to reinstall the front-end at `exe` into, or an error that says why `update` cannot
/// replace it: its directory is none that `cargo install` places a program in, or the run is
/// unmanaged, as the Nix package's is. `version` is the one to update to.
#[cgp_fn(CanChooseUpdateRoot)]
#[handle_error]
#[uses(CanReadEnv)]
pub fn update_root(&self, exe: &Path, version: &str) -> Result<PathBuf, Error> {
    if self.env_var(NO_MANAGE_ENV).is_some() {
        return Err(raise_error!(
            "cargo-cgp v{version} is published, but `cargo cgp update` does not replace this \
             cargo-cgp, because `{NO_MANAGE_ENV}` is set. The Nix package sets it, and is updated \
             through Nix"
        ));
    }
    let dir = exe.parent().unwrap_or(exe);
    match install_root_of(dir) {
        Some(root) => Ok(root.to_owned()),
        None => Err(raise_error!(
            "cargo-cgp v{version} is published, but `cargo cgp update` cannot replace this \
             cargo-cgp, because it is in `{}` and `cargo install` places programs only in a \
             directory named `bin`",
            dir.display()
        )),
    }
}

/// Reinstall the front-end from crates.io at exactly `version` into `root`. The version is named
/// because a bare `cargo install` picks the newest *stable* release, which is the wrong target for
/// a pre-release install moving to a newer pre-release. On Windows the running binary is locked
/// and this fails; we translate that into the manual commands the user can run from a shell
/// where `cargo-cgp` is not running.
///
/// Precondition: `root` is the running front-end's, as [`CanChooseUpdateRoot`] gives it. Otherwise
/// the running program stays as it is, and the `setup` that follows is still the old one's.
#[cgp_fn(CanReinstallFrontEnd)]
#[handle_error]
#[uses(CanRunProcess)]
pub fn reinstall_frontend(&self, version: &str, root: &Path) -> Result<(), Error> {
    let request = ProcessRequest::new("cargo").args(frontend_install_args(version, root));
    let output = self
        .run_process(&request, OutputMode::PassThrough)
        .raise_and_wrap_error::<io::Error>("failed to run `cargo install` (is cargo on PATH?)")?;

    if !output.success {
        // The root is quoted, since a home directory can have a space in its name.
        let install = format!(
            "cargo install {FRONTEND_CRATE} --version {version} --locked --root \"{}\"",
            root.display()
        );
        let note = if cfg!(windows) {
            "note: on Windows the running executable is locked and cannot be replaced in place\n"
        } else {
            ""
        };
        return Err(raise_error!(
            "`{install}` failed ({})\n\n\
             {note}\
             help: from a shell where cargo-cgp is not running, update by hand with:\n\
             \x20   {install}\n\
             \x20   cargo cgp setup",
            output.status
        ));
    }
    Ok(())
}

/// The `cargo install` arguments that install the front-end at `version` into `root`.
pub fn frontend_install_args(version: &str, root: &Path) -> Vec<OsString> {
    cargo_install_args(FRONTEND_CRATE, version, Some(root))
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
