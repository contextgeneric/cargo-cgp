//! `.wrap_error()` on a `Result` whose error is a foreign type, in a `#[handle_error]` body.
//!
//! `.wrap_error` wraps an error that is already the context's abstract `Error`.
//! `raw.parse::<u16>()` holds a `ParseIntError` instead. rustc reports `E0308`, "expected
//! associated type, found `ParseIntError`". The tool rewords it as `[CGP-E082]`, which names
//! `ParseIntError`, with the help to raise and wrap it in one call. The attribute lists the type,
//! so the call does not name it.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.

//@quality: acceptable
//@codes: CGP-E082

use core::num::ParseIntError;

use cgp::prelude::*;

#[cgp_fn]
#[handle_error(ParseIntError)]
pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
    raw.parse::<u16>().wrap_error("parsing {raw}")
}
fn main() {}
