//! `.wrap_error()` on a `Result` whose error is a foreign type, in a `#[handle_error]` body.
//!
//! `.wrap_error` wraps an error that is already the context's abstract `Error`, but
//! `raw.parse::<u16>()` holds a `ParseIntError`. rustc reports `E0308`, "expected associated type,
//! found `ParseIntError`", and the tool passes it through. The fix raises and wraps the error in
//! one call, as `.raise_and_wrap_error::<ParseIntError>("parsing {raw}")`.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: none

use core::num::ParseIntError;

use cgp::prelude::*;

#[cgp_fn]
#[handle_error(ParseIntError)]
pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
    raw.parse::<u16>().wrap_error("parsing {raw}")
}
fn main() {}
