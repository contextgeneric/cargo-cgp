//! A user's own error type with its own entry under `open`, routed to an error backend's raise
//! provider and checked.
//!
//! `App` opens `ErrorRaiserComponent` and wires `@ErrorRaiserComponent.ConfigError` to
//! `RaiseBoxedStdError`, which raises a source with an `ErrorImplKind`. `ConfigError` derives only
//! `Debug`, so it lacks one. The check leads with the `[CGP-E132]` cause that `ConfigError` has no
//! error kind, through the redirect. A help implements `core::error::Error` for the type. A second
//! help routes `ConfigError` to a raiser that formats it through `Debug`, in its entry
//! `@ErrorRaiserComponent.ConfigError`. The backend comes from the `cgp-test-error-std` auxiliary
//! crate.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@aux-build: cgp-test-error-std
//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E103 CGP-E132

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
        open ErrorRaiserComponent;
        ErrorTypeProviderComponent: UseBoxedStdErrorType,
        @ErrorRaiserComponent.ConfigError: RaiseBoxedStdError,
    }
}
check_components! { App { ErrorRaiserComponent: ConfigError, } }
fn main() {}
