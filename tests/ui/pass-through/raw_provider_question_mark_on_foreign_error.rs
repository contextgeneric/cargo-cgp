//! A `#[cgp_new_provider]` body that applies `?` to a foreign error.
//!
//! `ParsePortDirectly` is a raw provider impl, so `#[handle_error]` cannot apply to it. Its body
//! applies `?` to `parse::<u16>()`, whose `ParseIntError` has no conversion into the context's
//! error. rustc reports `E0277` on the `?` with a help that bounds the abstract error by `From`.
//! The tool keeps rustc's output unchanged.
//!
//! CGP error class: none; plain Rust the tool passes through.

use cgp::prelude::*;

#[cgp_component(PortParser)]
#[use_type(HasErrorType.Error)]
pub trait CanParsePort {
    fn parse_port(&self, text: &str) -> Result<u16, Error>;
}

#[cgp_new_provider]
impl<Context> PortParser<Context> for ParsePortDirectly
where
    Context: HasErrorType,
{
    fn parse_port(_context: &Context, text: &str) -> Result<u16, Context::Error> {
        let port = text.trim().parse::<u16>()?;
        Ok(port)
    }
}

fn main() {}
