//! The OS dynamic-library search path.
//!
//! The driver links `librustc_driver` from the sysroot, so that directory must be on the
//! loader's search path whenever the driver runs, both when cargo spawns it for the check
//! and when the preflight runs `cargo-cgp-driver --version` as a load test.

use std::env;
use std::ffi::{OsStr, OsString};
use std::path::Path;

use anyhow::Context;
use cgp::prelude::*;

use crate::effect::CanReadEnv;

/// The variable the platform's dynamic loader searches for the driver's compiler libraries.
#[cfg(target_os = "macos")]
pub const DYLIB_PATH_VAR: &str = "DYLD_FALLBACK_LIBRARY_PATH";
/// The variable the platform's dynamic loader searches for the driver's compiler libraries.
#[cfg(target_os = "windows")]
pub const DYLIB_PATH_VAR: &str = "PATH";
/// The variable the platform's dynamic loader searches for the driver's compiler libraries.
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub const DYLIB_PATH_VAR: &str = "LD_LIBRARY_PATH";

/// The front end's own dynamic-library search path with `dir` in front, for a program that has to
/// load `librustc_driver` from the sysroot.
#[cgp_fn(CanExtendDylibPath)]
#[uses(CanReadEnv)]
pub fn extended_dylib_path(&self, dir: &Path) -> anyhow::Result<OsString> {
    let existing = self.env_var(DYLIB_PATH_VAR);
    dylib_search_path(dir, existing.as_deref())
}

/// The search path with `dir` in front of the `existing` entries. An error when `dir` cannot be
/// one entry of the list, which happens when it contains the list separator (`:` on Unix).
pub fn dylib_search_path(dir: &Path, existing: Option<&OsStr>) -> anyhow::Result<OsString> {
    let mut entries = vec![OsString::from(dir)];
    if let Some(existing) = existing {
        entries.extend(env::split_paths(existing).map(OsString::from));
    }

    env::join_paths(entries).with_context(|| {
        format!(
            "the toolchain library directory {} cannot be added to {DYLIB_PATH_VAR}",
            dir.display()
        )
    })
}
