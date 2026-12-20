//! A user's own error type raised through an error backend's aggregate provider in
//! `DefaultNamespace`, and checked.
//!
//! `App` joins `DefaultNamespace` and wires `@cgp.core.error` to `UseBoxedStdError`, whose raiser
//! raises a source with an `ErrorImplKind`. `ConfigError` derives only `Debug`, so it lacks one.
//! The check leads with the `[CGP-E132]` cause that `ConfigError` has no error kind. A help
//! implements `core::error::Error` for the type. No help routes it, since the namespace's wiring
//! has no entry of the raiser's key for the help to rewrite. The backend comes from the
//! `cgp-test-error-std` auxiliary crate.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@aux-build: cgp-test-error-std
//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E103 CGP-E132

use cgp::core::error::ErrorRaiserComponent;
use cgp::prelude::*;
use cgp_test_error_std::UseBoxedStdError;

#[derive(Debug)]
pub struct ConfigError {
    pub line: u32,
}

pub struct App;
delegate_components! {
    App {
        namespace DefaultNamespace;
        @cgp.core.error: UseBoxedStdError,
    }
}
check_components! { App { ErrorRaiserComponent: ConfigError, } }
fn main() {}
