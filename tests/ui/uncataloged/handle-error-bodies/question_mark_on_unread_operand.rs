//! `?` on the result of a closure's call in a `#[handle_error]` body.
//!
//! The tool does not read the type of such a call, so it cannot name the foreign error, and keeps
//! rustc's `E0277`.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_fn]
#[handle_error]
pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
    let parse = |raw: &str| raw.parse::<u16>();
    Ok(parse(raw)?)
}

fn main() {}
