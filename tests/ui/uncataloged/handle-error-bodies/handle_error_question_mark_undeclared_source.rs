//! `?` on a foreign error inside a `#[handle_error]` body that does not declare the source.
//!
//! `parse_port` carries `#[handle_error]` without listing `ParseIntError`, and applies `?` to the
//! `Result<u16, ParseIntError>`. An untyped `.raise_error()` would fail here too, since nothing
//! declares the source. rustc reports `E0277` on the `?`, naming the generated `__Context__`, and
//! the tool passes it through.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_fn]
#[handle_error]
pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
    let port = raw.parse::<u16>()?;
    Ok(port)
}

fn main() {}
