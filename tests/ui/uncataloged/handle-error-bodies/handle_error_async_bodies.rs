//! The three mistakes of a `#[handle_error]` body in `async` functions.
//!
//! The body of an `async` function is a coroutine, as a closure is a body of its own. The tool does
//! not read what a `?` there returns to, and keeps rustc's `E0277`. It words the untyped
//! `.raise_error()` and the `.wrap_error()` on a foreign error as in any other function.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E081 CGP-E082

use cgp::prelude::*;

#[async_trait]
#[cgp_fn]
#[handle_error]
pub async fn question_port(&self, raw: &str) -> Result<u16, Error> {
    let port = raw.parse::<u16>()?;
    Ok(port)
}

#[async_trait]
#[cgp_fn]
#[handle_error]
pub async fn raise_port(&self, raw: &str) -> Result<u16, Error> {
    raw.parse::<u16>().raise_error()
}

#[async_trait]
#[cgp_fn]
#[handle_error]
pub async fn wrap_port(&self, raw: &str) -> Result<u16, Error> {
    raw.parse::<u16>().wrap_error("port")
}

fn main() {}
