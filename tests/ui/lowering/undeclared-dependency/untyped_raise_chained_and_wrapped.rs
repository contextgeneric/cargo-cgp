//! Untyped `.raise_and_wrap_error()` calls in an arm of the program's own `match`, after another
//! magic method, and in a function without a receiver.
//!
//! Each error is worded as one on `.raise_error()`, and typing the call as the help writes it would
//! lose the message. In `parse_scaled` the tool does not read the receiver, which a call with a
//! closure gives, so the help writes `E`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E081

use cgp::prelude::*;

#[cgp_fn]
#[handle_error]
pub fn parse_scaled(&self, raw: &str) -> Result<f64, Error> {
    match raw.parse::<u16>() {
        Ok(scale) => "1.5"
            .parse::<f64>()
            .map(|size| size * f64::from(scale))
            .raise_and_wrap_error("scale {scale}"),
        Err(_) => Ok(0.0),
    }
}

#[cgp_fn]
#[handle_error]
pub fn parse_twice(&self, raw: &str) -> Result<char, Error> {
    raw.parse::<u16>().raise_error()?;
    raw.parse::<char>().raise_and_wrap_error("a character")
}

#[cgp_fn]
#[handle_error]
pub fn parse_plain(raw: &str) -> Result<u16, Error> {
    raw.parse::<u16>().raise_and_wrap_error("port {raw}")
}

fn main() {}
