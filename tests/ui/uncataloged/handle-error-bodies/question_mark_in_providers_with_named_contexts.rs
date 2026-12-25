//! Mistakes in providers that name their context, one a type parameter and the other a concrete
//! type.
//!
//! The tool words the mistakes over the parameter `Context` as `[CGP-E080]` and `[CGP-E081]`. The
//! error of the concrete `App` is a `String`, so the `?` in its provider is plain Rust, and keeps
//! rustc's `E0277`.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.

//@quality: acceptable
//@codes: CGP-E080 CGP-E081

use cgp::core::error::ErrorTypeProviderComponent;
use cgp::prelude::*;

#[cgp_component(PortParser)]
#[use_type(HasErrorType.Error)]
pub trait CanParsePort {
    fn parse_port(&self, text: &str) -> Result<u16, Error>;
}

#[cgp_impl(new ParsePort)]
#[handle_error]
impl<Context> PortParser for Context {
    fn parse_port(&self, text: &str) -> Result<u16, Error> {
        Ok(text.parse::<u16>()?)
    }
}

#[cgp_impl(new RaisePort)]
#[handle_error]
impl<Context> PortParser for Context {
    fn parse_port(&self, text: &str) -> Result<u16, Error> {
        text.parse::<u16>().raise_error()
    }
}

pub struct App;

delegate_components! {
    App {
        ErrorTypeProviderComponent: UseType<String>,
        PortParserComponent: ParsePortForApp,
    }
}

#[cgp_impl(new ParsePortForApp)]
#[use_type(HasErrorType.Error)]
impl PortParser for App {
    fn parse_port(&self, text: &str) -> Result<u16, Error> {
        Ok(text.parse::<u16>()?)
    }
}

fn main() {}
