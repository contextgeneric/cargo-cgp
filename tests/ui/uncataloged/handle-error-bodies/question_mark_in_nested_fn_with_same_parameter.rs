//! `?` on a foreign error in a provider over `Context`, and in a function nested in it whose own
//! parameter has that name.
//!
//! `#[handle_error]` does not rewrite the nested function, whose `Context` is another parameter.
//! The tool words both `?`s as `[CGP-E080]`, so the help for the nested one names a magic method
//! that does not exist there.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E080

use cgp::prelude::*;

#[cgp_component(PortParser)]
#[use_type(HasErrorType.Error)]
pub trait CanParsePort {
    fn parse_port(&self, raw: &str) -> Result<u16, Error>;
}

#[cgp_impl(new AskPort)]
#[handle_error]
impl<Context> PortParser for Context {
    fn parse_port(&self, raw: &str) -> Result<u16, Error> {
        fn parse<Context: HasErrorType>(raw: &str) -> Result<u16, Context::Error> {
            Ok(raw.parse::<u16>()?)
        }
        parse::<Self>("80")?;
        Ok(raw.parse::<u16>()?)
    }
}

fn main() {}
