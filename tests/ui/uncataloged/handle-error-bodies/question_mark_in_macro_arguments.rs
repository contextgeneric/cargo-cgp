//! `?` on a foreign error in the arguments of `vec!` and `format!`.
//!
//! The program writes the `?`, so its caret stands there and not at the macro's call, and the tool
//! finds it as anywhere else in the body.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.

//@quality: acceptable
//@codes: CGP-E080

use cgp::prelude::*;

#[cgp_fn]
#[handle_error]
pub fn parse_ports(&self, raw: &str) -> Result<Vec<u16>, Error> {
    Ok(vec![raw.parse::<u16>()?])
}

#[cgp_fn]
#[handle_error]
pub fn parse_label(&self, raw: &str) -> Result<String, Error> {
    Ok(format!("{}", raw.parse::<u16>()?))
}

fn main() {}
