//! A `#[handle_error]` method on a context without the raiser with a context and with an incomplete
//! plain raiser.
//!
//! `parse_port` has a receiver, so its impl requires `CanRaiseErrorWithContext<ParseIntError>`, and
//! `App` wires no `ErrorRaiserWithContextComponent`. `App` also opens `ErrorRaiserComponent` with
//! an entry for `ParseIntError` alone. The tool's tree starts at `CanRaiseError<ParseIntError>`,
//! which nothing in the program requires, and ends at the missing `@ErrorRaiserComponent.String`;
//! the missing component with a context, which plain rustc names, appears nowhere.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/hidden-root-cause.md.

//@quality: hidden
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E103 CGP-E113

use core::num::ParseIntError;

use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::extra::error::DebugError;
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
    }
}
fn main() {
    let _ = App.parse_port("80");
}
