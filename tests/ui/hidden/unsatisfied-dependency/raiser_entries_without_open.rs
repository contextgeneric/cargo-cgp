//! Per-type raiser entries without `open ErrorRaiserComponent;`.
//!
//! `App` wires `@ErrorRaiserComponent.ParseIntError` and `@ErrorRaiserComponent.String`. The
//! component reaches these entries only through the redirect that `open` adds, so no lookup reaches
//! them. Calling `parse_port` fails. The tool reports "missing wiring for `ErrorRaiserComponent` on
//! `App`" with a help to wire it, without naming the `open` statement. The tree starts at the
//! called `ParsePort` and runs through `CanRaiseErrorWithContext<ParseIntError>` and
//! `RaiseErrorWithoutContext` to `CanRaiseError<ParseIntError>`, the raiser the call needs.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: CGP-E003 CGP-E101 CGP-E102 CGP-E104 CGP-E113

use core::num::ParseIntError;

use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
    RaiseErrorWithoutContext,
};
use cgp::extra::error::{DebugError, RaiseFrom};
use cgp::prelude::*;

#[cgp_fn]
#[handle_error(ParseIntError)]
pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
    raw.parse::<u16>().raise_error()
}

pub struct App;
delegate_components! {
    App {
        ErrorTypeProviderComponent: UseType<String>,
        ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
        @ErrorRaiserComponent.ParseIntError: DebugError,
        @ErrorRaiserComponent.String: RaiseFrom,
    }
}
fn main() {
    let _ = App.parse_port("80");
}
