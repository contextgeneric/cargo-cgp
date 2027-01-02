//! Locating the driver executable.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::{env, io};

use cgp::prelude::*;

use crate::config::DRIVER_ENV;
use crate::effect::{CanFindFile, CanLocateSelf, CanReadEnv, CanReadOverride};

/// Where the front-end found the driver it runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DriverOrigin {
    /// Named by the `DRIVER_ENV` override.
    Override,
    /// Beside the running `cargo-cgp`, where `cargo install` and `setup` put it.
    Sibling,
    /// On `PATH`, because none sits beside the running `cargo-cgp`.
    Path,
    /// Neither beside `cargo-cgp` nor on `PATH`; the bare name is left for the OS to fail on.
    Missing,
}

/// The driver executable the front-end runs, and where it was found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DriverLocation {
    /// The path to run: absolute when found, the bare executable name when
    /// [`DriverOrigin::Missing`].
    pub path: PathBuf,
    /// Where the path came from.
    pub origin: DriverOrigin,
}

impl DriverLocation {
    /// How a message names this driver: its path and where it came from, so a stale driver found on
    /// `PATH` is not mistaken for the one installed beside the front-end.
    pub fn describe(&self) -> String {
        let path = self.path.display();
        match self.origin {
            DriverOrigin::Override => format!("the cargo-cgp-driver at {path} (from {DRIVER_ENV})"),
            DriverOrigin::Sibling => format!("the cargo-cgp-driver at {path} (beside cargo-cgp)"),
            DriverOrigin::Path => format!(
                "the cargo-cgp-driver at {path} (found on PATH, since none is beside cargo-cgp)"
            ),
            DriverOrigin::Missing => {
                "the cargo-cgp-driver (none is beside cargo-cgp or on PATH)".to_owned()
            }
        }
    }
}

/// The file name of the driver on this platform, `driver_bin` with the suffix of an executable.
pub fn driver_file_name(driver_bin: &str) -> String {
    format!("{driver_bin}{}", env::consts::EXE_SUFFIX)
}

/// Resolve the `cargo-cgp-driver` executable: the [`DRIVER_ENV`] override unless it is empty, else
/// a sibling of the running front-end, else `PATH`; `driver_bin` gets the platform suffix here. See
/// `cgp-knowledge-base/cargo-cgp/implementation/executable-structure.md`.
#[cgp_fn(CanFindDriver)]
#[handle_error]
#[uses(CanReadEnv, CanReadOverride, CanLocateSelf, CanLocateDriver)]
pub fn driver_path(&self, driver_bin: &str) -> Result<DriverLocation, Error> {
    let file_name = driver_file_name(driver_bin);
    if let Some(explicit) = self.override_var(DRIVER_ENV) {
        return Ok(self.locate_driver(Some(explicit), None, None, &file_name));
    }

    let current = self
        .current_exe()
        .raise_and_wrap_error::<io::Error>("failed to locate the running cargo-cgp executable")?;
    let path_var = self.env_var("PATH");
    Ok(self.locate_driver(None, current.parent(), path_var.as_deref(), &file_name))
}

/// The decision behind `CanFindDriver`, over its inputs: the override, the front-end's directory,
/// and the `PATH` value. It asks the context only whether a candidate file exists.
#[cgp_fn(CanLocateDriver)]
#[uses(CanFindFile)]
pub fn locate_driver(
    &self,
    explicit: Option<OsString>,
    front_end_dir: Option<&Path>,
    path_var: Option<&OsStr>,
    file_name: &str,
) -> DriverLocation {
    if let Some(explicit) = explicit {
        return DriverLocation {
            path: PathBuf::from(explicit),
            origin: DriverOrigin::Override,
        };
    }

    if let Some(sibling) = front_end_dir
        .map(|dir| dir.join(file_name))
        .filter(|sibling| self.is_file(sibling))
    {
        return DriverLocation {
            path: sibling,
            origin: DriverOrigin::Sibling,
        };
    }

    let on_path = path_var.and_then(|path_var| {
        env::split_paths(path_var)
            .map(|dir| dir.join(file_name))
            .find(|candidate| self.is_file(candidate))
    });
    match on_path {
        Some(path) => DriverLocation {
            path,
            origin: DriverOrigin::Path,
        },
        None => DriverLocation {
            path: PathBuf::from(file_name),
            origin: DriverOrigin::Missing,
        },
    }
}
