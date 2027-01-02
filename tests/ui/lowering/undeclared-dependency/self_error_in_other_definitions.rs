//! `Self::Error` without its import in a `#[cgp_fn]` signature, a getter, a component's default
//! method, and a `#[cgp_module]`.
//!
//! Each definition gets one `[CGP-E035]`. rustc reports the getter's use and the default method's
//! twice, for `Self` and for `__Context__`, at one caret, and the tool drops the copy. The two
//! functions of the module share one impl, which one import fixes, so the tool drops the second
//! use.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E035

use cgp::prelude::*;

#[cgp_fn]
pub fn last_error(&self) -> Option<Self::Error> {
    None
}

#[cgp_auto_getter]
pub trait HasLastError {
    fn last_error(&self) -> &Option<Self::Error>;
}

#[cgp_module]
pub mod checks {
    pub fn first(&self) -> bool {
        let _error: Option<Self::Error> = None;
        true
    }

    pub fn second(&self) -> bool {
        let _error: Option<Self::Error> = None;
        true
    }
}

#[cgp_component(Validator)]
pub trait CanValidate {
    fn validate(&self) -> bool {
        let _error: Option<Self::Error> = None;
        true
    }
}

fn main() {}
