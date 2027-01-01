//! A trait in a `type` statement, where the key of an abstract type belongs.
//!
//! `App` imports the trait `std::error::Error` in place of the short name of the error type's key,
//! and `Other` names the consumer trait `HasErrorType` itself.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E063

use std::error::Error;

use cgp::prelude::*;

pub struct AppError;

pub struct App;

delegate_components! {
    App {
        type Error = AppError;
    }
}

pub struct Other;

delegate_components! {
    Other {
        type HasErrorType = AppError;
    }
}

fn main() {}
