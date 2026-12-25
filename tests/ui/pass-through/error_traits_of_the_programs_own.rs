//! Error traits of the program that have the names of CGP's, used as `#[handle_error]` would use
//! CGP's.
//!
//! The errors read as those of a mistake in a `#[handle_error]` body do. The tool knows CGP's
//! traits by the crate that defines them, so it keeps rustc's errors.
//!
//! CGP error class: none; plain Rust the tool passes through.

use cgp::prelude::*;

mod own {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasErrorType {
        type Error;
    }

    pub trait CanRaiseError<Source>: HasErrorType {
        fn raise_error(source: Source) -> Self::Error;
    }

    pub trait CanWrapError<Detail>: HasErrorType {
        fn wrap_error(error: Self::Error, detail: Detail) -> Self::Error;
    }
}

#[cgp_component(PortParser)]
#[use_type(own::HasErrorType.Error)]
pub trait CanParsePort {
    fn parse_port(&self, text: &str) -> Result<u16, Error>;
}

#[cgp_impl(new AskPort)]
#[use_type(own::HasErrorType.Error)]
impl<Context> PortParser for Context {
    fn parse_port(&self, text: &str) -> Result<u16, Error> {
        Ok(text.parse::<u16>()?)
    }
}

#[cgp_impl(new RaisePort)]
#[use_type(own::HasErrorType.Error)]
impl<Context> PortParser for Context {
    fn parse_port(&self, text: &str) -> Result<u16, Error> {
        match text.parse::<u16>() {
            Ok(port) => Ok(port),
            Err(error) => Err(<Self as own::CanRaiseError<_>>::raise_error(error)),
        }
    }
}

#[cgp_impl(new WrapPort)]
#[use_type(own::HasErrorType.Error)]
#[uses(own::CanWrapError<&'static str>)]
impl<Context> PortParser for Context {
    fn parse_port(&self, text: &str) -> Result<u16, Error> {
        match text.parse::<u16>() {
            Ok(port) => Ok(port),
            Err(error) => Err(<Self as own::CanWrapError<&'static str>>::wrap_error(
                error, "port",
            )),
        }
    }
}

fn main() {}
