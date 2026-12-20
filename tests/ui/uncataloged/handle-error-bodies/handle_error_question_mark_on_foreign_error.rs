//! `?` on a foreign error inside a `#[handle_error]` body whose context is fully wired.
//!
//! `parse_port` declares `ParseIntError` in `#[handle_error(ParseIntError)]`, but applies `?` to
//! the `Result<u16, ParseIntError>` directly. `?` converts through `From`, and the body's error is
//! the context's abstract `Error`. rustc reports `E0277`, "`?` couldn't convert the error to
//! `<__Context__ as HasErrorType>::Error`", which names the generated `__Context__`. The tool
//! passes it through. The fix raises the error before `?`, as `raw.parse::<u16>().raise_error()?`.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: none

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
    let port = raw.parse::<u16>()?;
    Ok(port)
}

pub struct App;
delegate_components! {
    App {
        open ErrorRaiserComponent;
        ErrorTypeProviderComponent: UseType<String>,
        ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
        @ErrorRaiserComponent.ParseIntError: DebugError,
        @ErrorRaiserComponent.String: RaiseFrom,
    }
}
fn main() {
    let _ = App.parse_port("80");
}
