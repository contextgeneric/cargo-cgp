//! A `#[handle_error]` method on a context that wires the plain raisers in full and omits the
//! raiser with a context.
//!
//! `parse_port` has a receiver, so its impl requires `CanRaiseErrorWithContext<ParseIntError>`.
//! `App` wires no `ErrorRaiserWithContextComponent`, as a context written for the plain raisers
//! alone. The tool names the missing component, with a help to wire it. The help names neither
//! `RaiseErrorWithoutContext`, the adapter that serves the component from the plain raisers, nor a
//! backend's aggregate provider.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E101 CGP-E104 CGP-E113

use core::num::ParseIntError;

use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::extra::error::{DebugError, RaiseFrom};
use cgp::prelude::*;

#[cgp_fn]
#[handle_error]
pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
    raw.parse::<u16>().raise_error::<ParseIntError>()
}

pub struct App;
delegate_components! {
    App {
        open ErrorRaiserComponent;
        ErrorTypeProviderComponent: UseType<String>,
        @ErrorRaiserComponent.ParseIntError: DebugError,
        @ErrorRaiserComponent.String: RaiseFrom,
    }
}
fn main() {
    let _ = App.parse_port("80");
}
