//! A `#[handle_error]` function whose `raise_error!` message the context's raiser does not cover.
//!
//! The tool recovers the missing raiser entry that rustc's `E0599` hides, as
//! ``[CGP-E003] missing wiring for `@ErrorRaiserComponent.ArgumentsWithContext<'_, App>` on `App` ``.
//! `raise_error!` raises an `ArgumentsWithContext<'_, App>`, so `parse_port` requires
//! `for<'__message> CanRaiseError<ArgumentsWithContext<'__message, Self>>`, while `App` opens its
//! raiser with entries for `ParseIntError` and `String` alone. Calling the method fails with
//! rustc's "the method exists but its trait bounds were not satisfied", whose note names the
//! `RedirectLookup` bound, and the call-site anchor walks `App: ParsePort` through the redirect to
//! the missing path entry.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E101 CGP-E103 CGP-E104 CGP-E113

use core::num::ParseIntError;

use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::extra::error::{DebugError, RaiseFrom};
use cgp::prelude::*;

#[cgp_fn]
#[handle_error(ParseIntError)]
pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
    if raw.is_empty() {
        return Err(raise_error!("no port given"));
    }
    raw.parse::<u16>().raise_error()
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
