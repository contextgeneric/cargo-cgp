//! A plain `#[cgp_impl]` body, without `#[handle_error]`, that applies `?` to a foreign error.
//!
//! `ParsePort`'s body applies `?` to `parse::<u16>()`, whose `ParseIntError` has no conversion into
//! the abstract `Error`. rustc reports `E0277` on the `?`, with a help that bounds
//! `<__Context__ as HasErrorType>::Error` by `From`. The tool rewords it as `[CGP-E080]`, which
//! names `ParseIntError`. The impl declares no raise bound, so the help names the typed
//! `.raise_error::<ParseIntError>()?` and says it is a magic method of `#[handle_error]`.
//!
//! CGP error class: none yet; a body mistake that `#[handle_error]` and its magic methods fix.

//@quality: acceptable
//@codes: CGP-E080

use cgp::prelude::*;

#[cgp_component(PortParser)]
#[use_type(HasErrorType.Error)]
pub trait CanParsePort {
    fn parse_port(&self, text: &str) -> Result<u16, Error>;
}

#[cgp_impl(new ParsePort)]
#[use_type(HasErrorType.Error)]
impl PortParser {
    fn parse_port(&self, text: &str) -> Result<u16, Error> {
        let port = text.trim().parse::<u16>()?;
        Ok(port)
    }
}

fn main() {}
