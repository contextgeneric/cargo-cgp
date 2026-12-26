//! Untyped `.raise_error()` calls in the arms of a `match` that the program writes.
//!
//! The tool reads the source from the `match` that the magic method writes for its own receiver,
//! and not from the program's around it. So both helps name `ParseIntError`, although
//! `parse_checked` matches on a `Result<&str, String>`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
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
