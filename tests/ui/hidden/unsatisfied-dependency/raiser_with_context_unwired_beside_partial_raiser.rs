//! A `#[handle_error]` method on a context without the raiser with a context and with an incomplete
//! plain raiser.
//!
//! `parse_port` has a receiver, so its impl requires `CanRaiseErrorWithContext<ParseIntError>`.
//! `App` wires no `ErrorRaiserWithContextComponent`. `App` also opens `ErrorRaiserComponent` with
//! an entry for `ParseIntError` alone. The tool reports "missing wiring for
//! `ErrorRaiserWithContextComponent` on `App`", the component that plain rustc names. The tree
//! starts at the called `ParsePort` and ends at that component's missing wiring. The incomplete
//! plain raiser does not appear, since the call does not need it.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E101 CGP-E104 CGP-E113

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
