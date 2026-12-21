//! A `#[cgp_new_provider]` body that raises an error through `CanRaiseError<_>` by hand.
//!
//! `ParsePortDirectly` is a raw provider impl, so `#[handle_error]` cannot apply to it. Its body
//! calls `<Context as CanRaiseError<_>>::raise_error`, which fixes no source type. The impl does
//! not bound the context by that trait. rustc reports `E0277` on the unmet `CanRaiseError<_>`
//! bound, and the tool keeps rustc's output unchanged.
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
        match text.trim().parse::<u16>() {
            Ok(port) => Ok(port),
            Err(error) => Err(<Context as CanRaiseError<_>>::raise_error(error)),
        }
    }
}

fn main() {}
