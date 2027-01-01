//! An `ErrorImplKind` bound that a program's own provider writes, outside any error raiser.
//!
//! `ClassifyKind` implements `Classifier<E>` for every `E: ErrorImplKind`, and `App` wires it.
//! The check of `ClassifierComponent: ConfigError` fails at that bound. The headline says that
//! `ConfigError` has no error kind, since it does not implement `Error`, as it does below an error
//! raiser. The `help` asks for that impl. None speaks of a raiser, since none takes the error.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E132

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
pub struct ConfigError {
    pub line: u32,
}

pub struct App;
delegate_components! {
    App {
        ClassifierComponent: ClassifyKind,
    }
}
check_components! { App { ClassifierComponent: ConfigError, } }
fn main() {}
