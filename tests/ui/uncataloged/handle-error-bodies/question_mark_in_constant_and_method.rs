//! A `?` that one macro writes in a constant and in a method of one provider.
//!
//! The two stand at one place, and the constant's comes first. Its own error, that a constant takes
//! no `?`, is plain Rust. The method's `?` is on a foreign error, which gets a `[CGP-E080]` where
//! it stands alone.
//!
//! The first `?` at the place decides, so rustc's error on the method's stays too, on the generated
//! `__Context__`. The tool drops only the help that writes a bound for `__Context__`.
//!
//! CGP error class: none yet; a `?` on a foreign error.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use core::num::ParseIntError;

use cgp::prelude::*;

macro_rules! port {
    ($raw:expr) => {
        $raw.parse::<u16>()?
    };
}

#[cgp_component(PortParser)]
#[use_type(HasErrorType.Error)]
pub trait CanParsePort {
    const PORT: Result<u16, ParseIntError>;

    fn parse_port(&self, raw: &str) -> Result<u16, Error>;
}

#[cgp_impl(new AskPort)]
#[use_type(HasErrorType.Error)]
impl PortParser {
    const PORT: Result<u16, ParseIntError> = Ok(port!("80"));

    fn parse_port(&self, raw: &str) -> Result<u16, Error> {
        Ok(port!(raw))
    }
}

fn main() {}
