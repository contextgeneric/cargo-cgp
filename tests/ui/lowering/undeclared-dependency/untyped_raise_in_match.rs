//! Untyped `.raise_error()` calls in the arms of a `match` that the program writes.
//!
//! The tool reads the source from the first `match` that overlaps the call, which is the program's
//! and not the magic method's. In `parse_port` that one is on an `Option`, so the help writes `E`.
//! In `parse_checked` it is on a `Result<&str, String>`, so the help names `String`, where the call
//! raises a `ParseIntError`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E081

use cgp::prelude::*;

#[cgp_fn]
#[handle_error]
pub fn parse_port(&self, raw: Option<&str>) -> Result<u16, Error> {
    match raw {
        Some(raw) => raw.parse::<u16>().raise_error(),
        None => Ok(0),
    }
}

#[cgp_fn]
#[handle_error]
pub fn parse_checked(&self, raw: Result<&str, String>) -> Result<u16, Error> {
    match raw {
        Ok(raw) => raw.parse::<u16>().raise_error(),
        Err(_) => Ok(0),
    }
}

fn main() {}
