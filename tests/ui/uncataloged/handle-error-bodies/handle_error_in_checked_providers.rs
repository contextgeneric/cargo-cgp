//! The three mistakes of a `#[handle_error]` body in providers that a context wires, checks, and
//! calls.
//!
//! The context wires every error component. Each provider gets the one report of its mistake, and
//! the checks and the calls add none.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.

//@quality: acceptable
//@codes: CGP-E080 CGP-E081 CGP-E082

use core::num::ParseIntError;

use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
    ErrorWrapperComponent, ErrorWrapperWithContextComponent, RaiseErrorWithoutContext,
    WrapErrorWithoutContext,
};
use cgp::extra::error::{DebugError, DiscardDetail};
use cgp::prelude::*;

#[cgp_component(PortParser)]
#[use_type(HasErrorType.Error)]
pub trait CanParsePort<Mode> {
    fn parse_port(&self, mode: Mode, raw: &str) -> Result<u16, Error>;
}

pub struct Ask;
pub struct Raise;
pub struct Wrap;

#[cgp_impl(new AskPort)]
#[handle_error]
impl PortParser<Ask> {
    fn parse_port(&self, _mode: Ask, raw: &str) -> Result<u16, Error> {
        Ok(raw.parse::<u16>()?)
    }
}

#[cgp_impl(new RaisePort)]
#[handle_error]
impl PortParser<Raise> {
    fn parse_port(&self, _mode: Raise, raw: &str) -> Result<u16, Error> {
        raw.parse::<u16>().raise_error()
    }
}

#[cgp_impl(new WrapPort)]
#[handle_error]
impl PortParser<Wrap> {
    fn parse_port(&self, _mode: Wrap, raw: &str) -> Result<u16, Error> {
        raw.parse::<u16>().wrap_error("port")
    }
}

pub struct App;

delegate_components! {
    App {
        open { ErrorRaiserComponent, PortParserComponent };
        ErrorTypeProviderComponent: UseType<String>,
        ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
        ErrorWrapperWithContextComponent: WrapErrorWithoutContext,
        ErrorWrapperComponent: DiscardDetail,
        @ErrorRaiserComponent.ParseIntError: DebugError,
        @ErrorRaiserComponent.String: cgp::extra::error::RaiseFrom,
        @PortParserComponent.Ask: AskPort,
        @PortParserComponent.Raise: RaisePort,
        @PortParserComponent.Wrap: WrapPort,
    }
}

check_components! {
    App {
        PortParserComponent: [Ask, Raise, Wrap],
    }
}

fn main() {
    let _ = App.parse_port(Ask, "80");
    let _ = App.parse_port(Raise, "80");
    let _ = App.parse_port(Wrap, "80");
}
