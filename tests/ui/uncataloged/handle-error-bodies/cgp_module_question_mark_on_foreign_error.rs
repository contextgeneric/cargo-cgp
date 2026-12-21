//! `?` on a foreign error inside a `#[cgp_module]` function under `#[handle_error]`.
//!
//! The module's `parse_port` declares `ParseIntError` in the module's `#[handle_error]`, but
//! applies `?` to the `Result<u16, ParseIntError>` directly. The module lowers its functions into
//! one blanket impl, as `#[cgp_fn]` does for one function. rustc reports `E0277`, "`?` couldn't
//! convert the error", naming the generated `__Context__`. The tool rewords it as `[CGP-E080]`,
//! which names `ParseIntError`, with the help to raise it with `.raise_error()?`.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.

//@quality: acceptable
//@codes: CGP-E080

use cgp::prelude::*;

#[cgp_module]
#[handle_error(ParseIntError)]
pub mod ports {
    use core::num::ParseIntError;

    pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
        let port = raw.parse::<u16>()?;
        Ok(port)
    }
}

fn main() {}
