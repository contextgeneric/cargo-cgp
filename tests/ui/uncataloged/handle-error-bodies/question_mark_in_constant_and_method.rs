//! A `?` that one macro writes in a constant and in a method of one provider.
//!
//! The two stand at one place, and the constant's comes first. Its own error, that a constant takes
//! no `?`, is plain Rust. The error on the conversion is about the method's, since a constant
//! returns nothing, so the tool words it as `[CGP-E080]`.
//!
//! CGP error class: none yet; a `?` on a foreign error.

//@quality: acceptable
//@codes: CGP-E080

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
