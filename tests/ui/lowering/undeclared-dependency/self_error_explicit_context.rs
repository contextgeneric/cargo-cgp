//! `Self::Error` without its import in a provider in the explicit-context form.
//!
//! `#[cgp_impl]` writes the body's `Self` as `Context`, the name that the program chose, so rustc
//! reports the type as not found for `Context`. The tool looks for `Self` and the reserved
//! `__Context__` alone, and leaves the error.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_component(Validator)]
pub trait CanValidate {
    fn validate(&self) -> bool;
}

#[cgp_impl(new ValidateExplicit)]
impl<Context> Validator for Context {
    fn validate(&self) -> bool {
        let _error: Option<Self::Error> = None;
        true
    }
}

fn main() {}
