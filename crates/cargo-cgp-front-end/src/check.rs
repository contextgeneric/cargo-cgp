//! Running the wrapped `cargo check`.

use std::io;

use cgp::prelude::*;

use crate::effect::{CanRunProcess, OutputMode};
use crate::launch::CanWrapCargo;

/// Run `cargo check` with the driver wired in as the workspace rustc wrapper, and return the exit
/// code to propagate; the driver transforms every diagnostic, so the front-end only launches cargo.
/// See `cgp-knowledge-base/cargo-cgp/implementation/executable-structure.md`.
#[cgp_fn(CanRunCheck)]
#[handle_error]
#[uses(CanWrapCargo, CanRunProcess)]
pub fn run_check(&self, forwarded_args: &[String]) -> Result<i32, Error> {
    let request = self.wrapped_cargo("check", forwarded_args, &[], &[])?;

    // Let cargo inherit our stdio so its output streams straight through untouched.
    let output = self
        .run_process(&request, OutputMode::PassThrough)
        .raise_and_wrap_error::<io::Error>("failed to run `cargo check` (is cargo on PATH?)")?;

    Ok(output.code)
}
