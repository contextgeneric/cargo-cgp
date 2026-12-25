//! Two providers that each write `Self::Error` without importing it.
//!
//! Each provider needs an import of its own, so the tool reports a `[CGP-E035]` for each one.
//! `self_error_used_twice` shows two uses in one provider, which it reports once.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E035

use cgp::prelude::*;

#[cgp_component(Validator)]
pub trait CanValidate {
    fn validate(&self) -> bool;
}

#[cgp_impl(new ValidateFirst)]
impl Validator {
    fn validate(&self) -> bool {
        let _error: Option<Self::Error> = None;
        true
    }
}

#[cgp_impl(new ValidateSecond)]
impl Validator {
    fn validate(&self) -> bool {
        let _error: Option<Self::Error> = None;
        true
    }
}

fn main() {}
