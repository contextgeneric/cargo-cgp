//! An error raiser that takes a type which implements `Error` only when the type in it does.
//!
//! `RaiseByKind` needs the kind of its source, and `App` wires it for every source. The source
//! `Traced<ConfigError>` has none, since `Traced<E>` implements `Error` where `E: Error`, and
//! `ConfigError` does not. The second `help` has the fix, another raiser for the source. The first
//! one asks for an impl that would conflict with the one of `Traced<E>`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: usability
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E132

use core::error::Error;
use core::fmt;

use cgp::core::base::traits::ErrorImplKind;
use cgp::core::error::{ErrorRaiser, ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::prelude::*;

#[cgp_impl(new RaiseByKind)]
#[use_type(HasErrorType.{Error = String})]
impl<E: ErrorImplKind> ErrorRaiser<E> {
    fn raise_error(_error: E) -> String {
        String::new()
    }
}

#[derive(Debug)]
pub struct Traced<E>(pub E);

impl<E> fmt::Display for Traced<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("traced")
    }
}

impl<E: Error> Error for Traced<E> {}

#[derive(Debug)]
pub struct ConfigError {
    pub line: u32,
}

pub struct App;
delegate_components! {
    App {
        ErrorTypeProviderComponent: UseType<String>,
        ErrorRaiserComponent: RaiseByKind,
    }
}
check_components! { App { ErrorRaiserComponent: Traced<ConfigError>, } }
fn main() {}
