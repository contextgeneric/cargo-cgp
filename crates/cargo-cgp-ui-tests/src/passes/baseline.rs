//! Plain `cargo check`'s side of the checks, from a run of it or from its committed snapshot.

use std::fs;
use std::path::Path;

use crate::harness::Run;
use crate::normalize::normalize_baseline;
use crate::passes::pass_paths::Paths;
use crate::snapshot::{Outcome, missing_snapshot, rust_stderr_path};

/// What plain `cargo check` makes of a fixture, as the status and pass-through checks compare it
/// with the tool's result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Baseline {
    /// Its rendered diagnostics, as [`normalize_baseline`] leaves them.
    pub stderr: String,
    /// Whether the fixture compiles.
    pub success: bool,
}

impl Baseline {
    /// The baseline that `run`, a run of plain `cargo check`, gives.
    pub fn from_run(run: &Run, paths: &Paths<'_>) -> Self {
        Baseline {
            stderr: normalize_baseline(
                &run.stderr,
                paths.harness_crate,
                paths.cgp_root,
                paths.sysroot,
            ),
            success: run.success,
        }
    }

    /// The baseline that `snapshot`, the text of a `.rust.stderr`, records.
    ///
    /// Postcondition: `success` holds iff no line of `snapshot` starts with `error`, since rustc
    /// fails exactly when it reports an error, and the snapshot keeps every error but cargo's own
    /// summary of the failure.
    pub fn from_snapshot(snapshot: String) -> Self {
        Baseline {
            success: !snapshot.lines().any(|line| line.starts_with("error")),
            stderr: snapshot,
        }
    }

    /// The baseline that `fixture`'s committed `.rust.stderr` records, or the mismatch that reports
    /// it missing.
    pub fn read_committed(fixture: &Path) -> Result<Self, Outcome> {
        let path = rust_stderr_path(fixture);
        match fs::read_to_string(&path) {
            Ok(snapshot) => Ok(Self::from_snapshot(snapshot)),
            Err(_) => Err(missing_snapshot(&path, "rust")),
        }
    }
}
