//! The isolated directories a wrapped build uses.

use std::ffi::OsString;
use std::path::PathBuf;

use cgp::prelude::*;

use crate::config::{CHECK_TARGET_DIR, CHECK_TARGET_SUBDIR, RUSTUP_TOOLCHAIN_ENV};
use crate::effect::{CanRunProcess, OutputMode, ProcessRequest};
use crate::launch::forwarded_flag::{
    forwarded_config, forwarded_manifest_path, forwards_target_dir,
};

/// Where a cargo command builds. Cargo holds a lock on each of the two while it does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuildDirs {
    /// The directory of the final artifacts, cargo's `build.target-dir`.
    pub target: PathBuf,
    /// The directory of the intermediate ones, cargo's `build.build-dir`, or `None` when that is
    /// the target directory too.
    pub build: Option<PathBuf>,
}

/// The directories the tool chooses for a wrapped command, or `None` when the caller forwarded
/// a `--target-dir`; `wrapped` is the request whose toolchain the query runs under. See
/// `cgp-knowledge-base/cargo-cgp/implementation/executable-structure.md`.
#[cgp_fn(CanChooseBuildDirs)]
#[uses(CanAskBuildDirs)]
pub fn default_build_dirs(
    &self,
    wrapped: &ProcessRequest,
    forwarded_args: &[String],
) -> Option<BuildDirs> {
    if forwards_target_dir(forwarded_args) {
        return None;
    }
    Some(cgp_build_dirs(
        self.cargo_build_dirs(wrapped, forwarded_args),
    ))
}

/// The directories a wrapped build uses given the project's own as cargo reports them: the `cgp`
/// subdirectory of each, or the relative `CHECK_TARGET_DIR` when cargo could not say.
pub fn cgp_build_dirs(project: Option<BuildDirs>) -> BuildDirs {
    match project {
        Some(BuildDirs { target, build }) => BuildDirs {
            target: target.join(CHECK_TARGET_SUBDIR),
            build: build.map(|dir| dir.join(CHECK_TARGET_SUBDIR)),
        },
        None => BuildDirs {
            target: PathBuf::from(CHECK_TARGET_DIR),
            build: None,
        },
    }
}

/// The directories in `cargo metadata`'s JSON output, or `None` when the output is not that JSON.
/// A cargo that does not know `build.build-dir` leaves its field out, and builds in the target
/// directory alone.
pub fn parse_build_dirs(metadata_json: &str) -> Option<BuildDirs> {
    let value: serde_json::Value = serde_json::from_str(metadata_json).ok()?;
    let directory = |field: &str| value.get(field)?.as_str().map(PathBuf::from);
    let target = directory("target_directory")?;
    let build = directory("build_directory").filter(|build| *build != target);
    Some(BuildDirs { target, build })
}

/// Ask cargo, through `cargo metadata --no-deps` under the wrapped request's toolchain, for the
/// build directories of the package the forwarded arguments select; any failure is `None`. See
/// `cgp-knowledge-base/cargo-cgp/implementation/executable-structure.md`.
#[cgp_fn(CanAskBuildDirs)]
#[uses(CanRunProcess)]
pub fn cargo_build_dirs(
    &self,
    wrapped: &ProcessRequest,
    forwarded_args: &[String],
) -> Option<BuildDirs> {
    let mut request = ProcessRequest::new("cargo").args(metadata_query_args(forwarded_args));
    if let Some(toolchain) = wrapped.env_value(RUSTUP_TOOLCHAIN_ENV) {
        request = request.env(RUSTUP_TOOLCHAIN_ENV, toolchain);
    }
    let output = self.run_process(&request, OutputMode::Capture).ok()?;
    if !output.success {
        return None;
    }
    parse_build_dirs(&String::from_utf8_lossy(&output.stdout))
}

/// The arguments that make cargo build in `dirs`. The later value of a `--config` key wins, and
/// one on the command line wins over the environment, so these go after the user's own.
pub fn build_dir_args(dirs: &BuildDirs) -> Vec<OsString> {
    let mut args = vec!["--target-dir".into(), dirs.target.clone().into()];
    // Cargo reads `{…}` in this key as a variable, so a path that has a brace cannot be given.
    let build = dirs.build.as_ref().map(|dir| dir.display().to_string());
    if let Some(build) = build.filter(|dir| !dir.contains(['{', '}'])) {
        let quoted = build.replace('\\', "\\\\").replace('"', "\\\"");
        args.push("--config".into());
        args.push(format!("build.build-dir=\"{quoted}\"").into());
    }
    args
}

/// The `cargo metadata` arguments that ask for the build directories of the package the
/// forwarded arguments select.
pub fn metadata_query_args(forwarded_args: &[String]) -> Vec<String> {
    let mut args: Vec<String> = ["metadata", "--no-deps", "--format-version", "1"]
        .map(str::to_owned)
        .to_vec();
    if let Some(manifest_path) = forwarded_manifest_path(forwarded_args) {
        args.push("--manifest-path".to_owned());
        args.push(manifest_path);
    }
    for config in forwarded_config(forwarded_args) {
        args.push("--config".to_owned());
        args.push(config);
    }
    args
}
