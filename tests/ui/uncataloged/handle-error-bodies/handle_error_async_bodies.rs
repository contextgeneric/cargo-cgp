//! The three mistakes of a `#[handle_error]` body in `async` functions.
//!
//! The compiler makes a coroutine of the body of an `async` function, whose future gives the
//! `Result`. The tool reads that `Result`, and words the `?`, the untyped `.raise_error()`, and the
//! `.wrap_error()` on a foreign error as in any other function.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.

//@quality: acceptable
//@codes: CGP-E080 CGP-E081 CGP-E082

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
