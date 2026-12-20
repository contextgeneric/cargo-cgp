//! A user's own error type that implements neither `Error` nor `Display`, routed to an error
//! backend's raise provider and checked.
//!
//! `ConfigError` derives only `Debug`. `RaiseBoxedStdError` raises a source with an
//! `ErrorImplKind`, which every `core::error::Error` type has. `ConfigError` lacks one. The check
//! reports ``[CGP-E001] the trait bound `ConfigError: ErrorImplKind` is not satisfied`` over the
//! chain from `CanRaiseError<ConfigError>`, and so names a kind trait the user never wrote. The
//! output names neither fix: an impl of `core::error::Error` for the type, or a route to a raiser
//! that formats it through `Debug`. The backend comes from the `cgp-test-error-std` auxiliary
//! crate.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@aux-build: cgp-test-error-std
//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E117

use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::prelude::*;
use cgp_test_error_std::{RaiseBoxedStdError, UseBoxedStdErrorType};

#[derive(Debug)]
pub struct ConfigError {
    pub line: u32,
}

pub struct App;
delegate_components! {
    App {
        ErrorTypeProviderComponent: UseBoxedStdErrorType,
        ErrorRaiserComponent: RaiseBoxedStdError,
    }
}
check_components! { App { ErrorRaiserComponent: ConfigError, } }
fn main() {}
