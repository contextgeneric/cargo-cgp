//! An `ErrorImplKind` bound on a type that implements `Error` only when the type in it does.
//!
//! `ClassifyKind` implements `Classifier<E>` for every `E: ErrorImplKind`, and `App` wires it.
//! `Traced<E>` implements `Error` where `E: Error`, and `Box<E>` and `&E` do so too.
//! `ConfigError` does not. So the cause names `ConfigError`, the type that the program can
//! change, and not the one around it, which has its impl already. The three entries have this one
//! cause, so they share one error.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E132

use core::error::Error;
use core::fmt;

use cgp::core::base::traits::ErrorImplKind;
use cgp::prelude::*;

#[cgp_component(Classifier)]
pub trait CanClassify<E> {
    fn classify(&self, error: &E) -> bool;
}

#[cgp_impl(new ClassifyKind)]
impl<E: ErrorImplKind> Classifier<E> {
    fn classify(&self, _error: &E) -> bool {
        true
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
        ClassifierComponent: ClassifyKind,
    }
}
check_components! {
    App {
        ClassifierComponent: [
            Traced<ConfigError>,
            Box<ConfigError>,
            &'static ConfigError,
        ],
    }
}
fn main() {}
