//! A `#[handle_error]` function generic over its source error, called with a user's error type that
//! an error backend cannot raise.
//!
//! `load_value<E>` raises its `E`. `main` calls it with `Err::<u32, _>(ConfigError { line: 3 })`, a
//! generic constructor call, and `ConfigError` derives only `Debug`. The call-site anchor unifies
//! the constructor's argument with its input, so it types the argument as
//! `Result<u32, ConfigError>`. The block leads with the `[CGP-E132]` cause that `ConfigError` has
//! no error kind, through `CanRaiseErrorWithContext` and `RaiseBoxedStdError`. It gives the helps
//! of `user_error_routed_to_raise_provider`, which checks the same type. The backend comes from
//! the `cgp-test-error-std` auxiliary crate.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@aux-build: cgp-test-error-std
//@quality: acceptable
//@codes: CGP-E003 CGP-E101 CGP-E102 CGP-E104 CGP-E132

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
