//! A user's own error type that implements neither `Error` nor `Display`, routed to an error
//! backend's raise provider and checked.
//!
//! `ConfigError` derives only `Debug`. `RaiseBoxedStdError` raises a source with an
//! `ErrorImplKind`, which every `core::error::Error` type has. `ConfigError` lacks one. The check
//! leads with the `[CGP-E132]` cause that `ConfigError` has no error kind, since it does not
//! implement `core::error::Error`, over the chain from `CanRaiseError<ConfigError>`. The program
//! owns the type, so a help implements `core::error::Error` for it. A second help replaces the bare
//! `ErrorRaiserComponent` entry with `open` and per-type entries, with `ConfigError` routed to a
//! raiser that formats it through `Debug`, since a bare key beside `open` conflicts. The backend
//! comes from the `cgp-test-error-std` auxiliary crate.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@aux-build: cgp-test-error-std
//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E132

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
