//! A `#[handle_error]` function whose return type names a concrete error instead of `Error`.
//!
//! `check_code` returns `Result<u32, String>`, while `raise_error!` gives the context's abstract
//! `Error`, so rustc reports `E0308`, "expected `String`, found associated type", and the tool
//! passes it through. The fix returns `Result<u32, Error>`, or pins the type with
//! `#[use_type(HasErrorType.{Error = String})]`.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_fn]
#[handle_error]
pub fn check_code(&self, code: u32) -> Result<u32, String> {
    if code == 0 {
        Ok(code)
    } else {
        Err(raise_error!("code {code}"))
    }
}
fn main() {}
