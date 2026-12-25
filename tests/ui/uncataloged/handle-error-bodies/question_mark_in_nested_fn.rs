//! `?` on a foreign error in a function nested in a `#[handle_error]` body.
//!
//! `#[handle_error]` does not rewrite nested items. The nested function sits in the impl of the
//! `#[cgp_fn]` and returns the abstract error of its own parameter, so the tool reports a
//! `[CGP-E080]` whose help names a magic method that does not exist there.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E080

use cgp::prelude::*;

#[cgp_fn]
#[handle_error]
pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
    fn parse<Context: HasErrorType>(raw: &str) -> Result<u16, Context::Error> {
        let port = raw.parse::<u16>()?;
        Ok(port)
    }
    parse::<Self>(raw)
}

fn main() {}
