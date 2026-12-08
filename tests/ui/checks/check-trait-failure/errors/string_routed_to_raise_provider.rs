//! A `String` source routed to `cgp-error-std`'s raise provider, checked for `String`.
//!
//! `RaiseBoxedStdError` raises any source with an `ErrorImplKind`: the kind trait's blanket impl
//! covers the standard errors, and the backend declares the formatted messages of
//! `#[handle_error]` itself, but nothing gives `String` a kind. The check names the provider's
//! `E: ErrorImplKind` bound, ``[CGP-E001] the trait bound `String: ErrorImplKind` is not
//! satisfied``, over the chain from `CanRaiseError<String>`, though the user never wrote the kind
//! trait; the fix routes `String` to `DisplayBoxedStdError` behind `open ErrorRaiserComponent;`.
//! The backend comes from the `cgp-test-error-std` auxiliary crate.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@aux-build: cgp-test-error-std
//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E117

use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::prelude::*;
use cgp_test_error_std::{RaiseBoxedStdError, UseBoxedStdError};

pub struct App;

delegate_components! {
    App {
        ErrorTypeProviderComponent: UseBoxedStdError,
        ErrorRaiserComponent: RaiseBoxedStdError,
    }
}

check_components! {
    App {
        ErrorRaiserComponent: String,
    }
}

fn main() {}
