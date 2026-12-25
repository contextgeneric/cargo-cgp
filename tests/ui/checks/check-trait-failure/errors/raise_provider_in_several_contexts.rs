//! An error type without an error kind, checked on contexts that wire the raiser in two ways.
//!
//! `Bare` wires `ErrorRaiserComponent` itself, and `Opened` wires `ConfigError` under an `open`
//! statement. Each block is `[CGP-E132]`, and its second `help` follows the context's own entry:
//! `Bare`'s replaces the bare entry, and `Opened`'s routes `ConfigError` to another raiser.
//! `Service<u8>` is wired as `Bare` is, and `Service<u16>` as `Opened` is. The second `help` for
//! `Service<u16>` tells the reader to replace an entry that only `Service<u8>` has. That is wrong:
//! the first entry on the struct `Service` is read, whatever its arguments.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@aux-build: cgp-test-error-std
//@quality: usability
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E103 CGP-E132

use std::marker::PhantomData;

use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::prelude::*;
use cgp_test_error_std::{RaiseBoxedStdError, UseBoxedStdErrorType};

#[derive(Debug)]
pub struct ConfigError;

pub struct Bare;

delegate_components! {
    Bare {
        ErrorTypeProviderComponent: UseBoxedStdErrorType,
        ErrorRaiserComponent: RaiseBoxedStdError,
    }
}

pub struct Opened;

delegate_components! {
    Opened {
        open ErrorRaiserComponent;

        ErrorTypeProviderComponent: UseBoxedStdErrorType,
        @ErrorRaiserComponent.ConfigError: RaiseBoxedStdError,
    }
}

pub struct Service<T>(pub PhantomData<T>);

delegate_components! {
    Service<u8> {
        ErrorTypeProviderComponent: UseBoxedStdErrorType,
        ErrorRaiserComponent: RaiseBoxedStdError,
    }
}

delegate_components! {
    Service<u16> {
        open ErrorRaiserComponent;

        ErrorTypeProviderComponent: UseBoxedStdErrorType,
        @ErrorRaiserComponent.ConfigError: RaiseBoxedStdError,
    }
}

check_components! {
    Bare {
        ErrorRaiserComponent: ConfigError,
    }
}

check_components! {
    Opened {
        ErrorRaiserComponent: ConfigError,
    }
}

check_components! {
    #[check_trait(CheckBareService)]
    Service<u8> {
        ErrorRaiserComponent: ConfigError,
    }
}

check_components! {
    #[check_trait(CheckOpenedService)]
    Service<u16> {
        ErrorRaiserComponent: ConfigError,
    }
}

fn main() {}
