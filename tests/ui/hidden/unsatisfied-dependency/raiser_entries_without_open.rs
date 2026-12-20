//! Per-type raiser entries without `open ErrorRaiserComponent;`.
//!
//! `App` wires `@ErrorRaiserComponent.ParseIntError` and `@ErrorRaiserComponent.String`, which the
//! component reaches only through the redirect that `open` adds, so the entries route nothing.
//! Calling `parse_port` fails, and the tool reports "missing wiring for `ErrorRaiserComponent` on
//! `App`" with a help to wire it, without naming the `open` statement, and lists the two chains,
//! for `CanRaiseError<ParseIntError>` and `CanRaiseError<String>`, without the branch that joins
//! them.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: CGP-E001 CGP-E101 CGP-E113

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
