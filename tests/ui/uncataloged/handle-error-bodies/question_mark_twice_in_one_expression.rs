//! Several `?` on foreign errors in one expression, two of them on one value.
//!
//! The tool finds the `?` that ends at the caret, so each `[CGP-E080]` names the error of its own.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.

//@quality: acceptable
//@codes: CGP-E080

use std::num::ParseFloatError;

use cgp::prelude::*;

#[cgp_fn]
#[handle_error]
pub fn parse_pair(&self, raw: &str) -> Result<f64, Error> {
    let level = f64::from(raw.parse::<u16>()?) + raw.parse::<f64>()?;
    Ok(level)
}

#[cgp_fn]
#[handle_error]
pub fn parse_twice(&self, raw: Result<Result<u16, ParseFloatError>, String>) -> Result<u16, Error> {
    Ok(raw??)
}

fn main() {}
