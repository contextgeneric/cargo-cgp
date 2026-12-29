//! An `ErrorImplKind` bound that a program's own provider writes, outside any error raiser.
//!
//! `ClassifyKind` implements `Classifier<E>` for every `E: ErrorImplKind`, and `App` wires it.
//! The check of `ClassifierComponent: ConfigError` fails at that bound. The headline names
//! `ConfigError: std::error::Error`, which the impl of `ErrorImplKind` needs. No error raiser is
//! above the bound, so the chain ends at it as an ordinary `[CGP-E117]` bound, without the
//! error-kind helps.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E101 CGP-E102 CGP-E117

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
