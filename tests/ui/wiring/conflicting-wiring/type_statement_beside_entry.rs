//! Two bindings of one abstract type, by a `type` statement and in another way.
//!
//! `Both` binds the error type by the key's short name, and wires the key itself below it.
//! `Joined` joins `DefaultNamespace`, which redirects the key to a path, so the plain statement
//! wires a key that is taken.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).

//@quality: acceptable
//@codes: CGP-E010 CGP-E013

use cgp::core::error::ErrorTypeProviderComponent;
use cgp::core::error::error_type_provider::Error;
use cgp::prelude::*;

pub struct AppError;

pub struct Both;

delegate_components! {
    Both {
        type Error = AppError;

        ErrorTypeProviderComponent: UseType<String>,
    }
}

pub struct Joined;

delegate_components! {
    Joined {
        namespace DefaultNamespace;

        type Error = AppError;
    }
}

fn main() {}
