//! A plain `#[cgp_impl]` body, without `#[handle_error]`, that applies `?` to a foreign error.
//!
//! `ParsePort`'s body applies `?` to `parse::<u16>()`, whose `ParseIntError` has no conversion into
//! the abstract `Error`. rustc reports `E0277` on the `?`, with a help that bounds
//! `<__Context__ as HasErrorType>::Error` by `From`. The tool keeps the error and drops that help,
//! whose bound names the generated `__Context__`. Nothing says that `#[handle_error]` with
//! `.raise_error()` raises the error instead.
//!
//! CGP error class: none yet; a body mistake that `#[handle_error]` and its magic methods fix.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: none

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
