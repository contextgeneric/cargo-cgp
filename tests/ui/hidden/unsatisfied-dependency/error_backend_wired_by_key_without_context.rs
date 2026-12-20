//! An error backend wired by key in the v0.8.0 form, called through a `#[handle_error]` method.
//!
//! `App` wires `ErrorTypeProviderComponent: UseBoxedStdErrorType` and
//! `ErrorRaiserComponent: RaiseBoxedStdError`, and no `ErrorRaiserWithContextComponent`. That
//! wiring still compiles, and the context first fails where a call needs the raiser with a context,
//! here the `#[handle_error]` method `check_code`. Its impl requires
//! `CanRaiseErrorWithContext<FormattedArguments<'_>>`. The tool names the missing
//! `ErrorRaiserWithContextComponent`, with a help to wire it. The help names neither
//! `RaiseErrorWithoutContext` nor the backend's aggregate provider. The backend comes from the
//! `cgp-test-error-std` auxiliary crate.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@aux-build: cgp-test-error-std
//@quality: acceptable
//@codes: CGP-E003 CGP-E101 CGP-E104 CGP-E113

use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::prelude::*;
use cgp_test_error_std::{RaiseBoxedStdError, UseBoxedStdErrorType};

#[cgp_fn]
#[handle_error]
pub fn check_code(&self, code: u32) -> Result<u32, Error> {
    if code == 0 {
        Ok(code)
    } else {
        Err(raise_error!("code {code}"))
    }
}

pub struct App;
delegate_components! {
    App {
        ErrorTypeProviderComponent: UseBoxedStdErrorType,
        ErrorRaiserComponent: RaiseBoxedStdError,
    }
}
fn main() {
    let _ = App.check_code(1);
}
