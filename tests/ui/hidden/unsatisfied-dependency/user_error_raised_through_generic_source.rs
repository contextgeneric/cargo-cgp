//! A `#[handle_error]` function generic over its source error, called with a user's error type that
//! an error backend cannot raise.
//!
//! `load_value<E>` raises its `E`. `main` calls it with `ConfigError`, which derives only `Debug`.
//! The raise bound sits on the impl, so the call names the concrete source. The tool falls back to
//! the text rewrite `[CGP-E002]`. Its message says that `RaiseBoxedStdError` does not implement the
//! provider trait `ErrorRaiser<ConfigError>` for `App`. `ErrorImplKind`, the bound that fails,
//! appears only in rustc's quoted impl of `RaiseBoxedStdError`. The same type checked by
//! `user_error_routed_to_raise_provider` gets the cause as its headline. The backend comes from the
//! `cgp-test-error-std` auxiliary crate.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@aux-build: cgp-test-error-std
//@quality: usability
//@codes: CGP-E002

use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
    RaiseErrorWithoutContext,
};
use cgp::prelude::*;
use cgp_test_error_std::{RaiseBoxedStdError, UseBoxedStdErrorType};

#[derive(Debug)]
pub struct ConfigError {
    pub line: u32,
}

#[cgp_fn]
#[handle_error]
pub fn load_value<E>(&self, result: Result<u32, E>) -> Result<u32, Error> {
    result.raise_error::<E>()
}

pub struct App;
delegate_components! {
    App {
        ErrorTypeProviderComponent: UseBoxedStdErrorType,
        ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
        ErrorRaiserComponent: RaiseBoxedStdError,
    }
}
fn main() {
    let _ = App.load_value(Err::<u32, _>(ConfigError { line: 3 }));
}
