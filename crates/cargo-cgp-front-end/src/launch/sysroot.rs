//! Discovering the toolchain sysroot.

use std::io;
use std::path::PathBuf;
use std::string::FromUtf8Error;

use cgp::prelude::*;

use crate::effect::{CanRunProcess, OutputMode, ProcessRequest};
use crate::report::quoted_output;

/// Query a toolchain's sysroot by running `rustc --print sysroot`, through `rustup run <toolchain>`
/// when `toolchain` is `Some`, so the driver gets the pinned sysroot; see
/// `cgp-knowledge-base/cargo-cgp/implementation/executable-structure.md`.
#[cgp_fn(CanFindSysroot)]
#[handle_error]
#[uses(CanRunProcess)]
pub fn sysroot(&self, rustc: &str, toolchain: Option<&str>) -> Result<PathBuf, Error> {
    let (program, args) = sysroot_command(rustc, toolchain);
    let output = self
        .run_process(
            &ProcessRequest::new(program).args(args),
            OutputMode::Capture,
        )
        .raise_and_wrap_error::<io::Error>("failed to run `{rustc} --print sysroot`")?;

    if !output.success {
        // Include the compiler's own stderr: when this probe fails it is almost never
        // rustc rejecting the query but the process failing to start, and the reason is
        // only ever in that stream. A dynamic-loader failure is the archetype: it exits
        // 127 with `error while loading shared libraries: …` on stderr, which the status
        // alone reduces to an unexplained number.
        return Err(raise_error!(
            "`{rustc} --print sysroot` failed ({}){}",
            output.status,
            format_stderr(&output.stderr)
        ));
    }

    let path = String::from_utf8(output.stdout).raise_and_wrap_error::<FromUtf8Error>(
        "`rustc --print sysroot` produced non-UTF-8 output",
    )?;

    Ok(PathBuf::from(path.trim()))
}

/// The program and arguments [`CanFindSysroot`] runs: `<rustc> --print sysroot`, through
/// `rustup run <toolchain>` when a toolchain is forced.
pub fn sysroot_command(rustc: &str, toolchain: Option<&str>) -> (String, Vec<String>) {
    let print = ["--print", "sysroot"].map(str::to_owned);
    match toolchain {
        Some(toolchain) => (
            "rustup".to_owned(),
            ["run", toolchain, rustc]
                .map(str::to_owned)
                .into_iter()
                .chain(print)
                .collect(),
        ),
        None => (rustc.to_owned(), print.to_vec()),
    }
}

/// A failed probe's stderr as a quoted block to append to the error ([`quoted_output`]), or
/// nothing when it is empty. Lossy-decoded, since a loader message is written by the OS rather
/// than by rustc and is not guaranteed to be UTF-8, and a mangled byte is no reason to withhold
/// the diagnosis.
pub fn format_stderr(stderr: &[u8]) -> String {
    quoted_output(&String::from_utf8_lossy(stderr))
}
