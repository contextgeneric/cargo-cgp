//! Resolving and querying the pinned toolchain: [`PINNED_TOOLCHAIN`] or the [`TOOLCHAIN_ENV`]
//! override, queried through rustup; see
//! `cgp-knowledge-base/cargo-cgp/implementation/distribution/provisioning.md`.

use std::io::{self, ErrorKind};

use cgp::prelude::*;

use crate::config::{PINNED_TOOLCHAIN, TOOLCHAIN_ENV};
use crate::effect::{CanReadOverride, CanRunProcess, OutputMode, ProcessRequest};

/// The toolchain cargo-cgp manages: the [`TOOLCHAIN_ENV`] override if set and not empty, else the
/// [`PINNED_TOOLCHAIN`] baked in at build time.
#[cgp_fn(CanReadPinnedToolchain)]
#[uses(CanReadOverride)]
pub fn pinned_toolchain(&self) -> String {
    self.override_var(TOOLCHAIN_ENV)
        .and_then(|toolchain| toolchain.into_string().ok())
        .unwrap_or_else(|| PINNED_TOOLCHAIN.to_owned())
}

/// The failures of a toolchain query, over the context's error.
#[cgp_module(HasToolchainErrorType)]
#[use_type(HasErrorType.Error)]
pub mod toolchain_error_types {
    use super::HasErrorType;

    /// Why `CanReadRustcVersion` could not read a toolchain's compiler.
    #[derive(Debug)]
    pub enum ToolchainError {
        /// `rustup` could not be started, so no toolchain can be queried or installed.
        RustupMissing,
        /// rustup ran but the query failed, usually because the toolchain is not installed.
        QueryFailed {
            /// rustup's stderr, which says why.
            stderr: String,
        },
        /// Any other failure to run the query or read its output.
        Other(Error),
    }
}

/// The `rustc --version` line of `toolchain`, run as `rustup run <toolchain> rustc --version`; see
/// `cgp-knowledge-base/cargo-cgp/implementation/distribution/provisioning.md`.
#[cgp_fn(CanReadRustcVersion)]
#[handle_error]
#[use_type(HasToolchainErrorType.{open ToolchainError})]
#[uses(CanRunProcess)]
pub fn rustc_version(&self, toolchain: &str) -> Result<String, ToolchainError> {
    let request = ProcessRequest::new("rustup").args(["run", toolchain, "rustc", "--version"]);
    let output = match self.run_process(&request, OutputMode::Capture) {
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Err(ToolchainError::RustupMissing);
        }
        started => started
            .raise_and_wrap_error::<io::Error>("failed to run `rustup run … rustc --version`")
            .map_err(ToolchainError::Other)?,
    };

    if !output.success {
        return Err(ToolchainError::QueryFailed {
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        });
    }

    String::from_utf8(output.stdout)
        .map(|version| version.trim().to_owned())
        .map_err(|_| {
            ToolchainError::Other(raise_error!("`rustc --version` produced non-UTF-8 output"))
        })
}
