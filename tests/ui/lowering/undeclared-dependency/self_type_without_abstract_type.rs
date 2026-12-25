//! `Self::Missing`, which no trait declares, and `Self::Kind`, which only a plain trait declares,
//! in a provider.
//!
//! The tool names an import only for an abstract type that `#[cgp_type]` defines, so it leaves both
//! of rustc's `E0220`s.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

pub trait HasKind {
    type Kind;
}

#[cgp_component(Validator)]
pub trait CanValidate {
    fn validate(&self) -> bool;
}

#[cgp_impl(new ValidateMissing)]
impl Validator {
    fn validate(&self) -> bool {
        let _missing: Option<Self::Missing> = None;
        let _kind: Option<Self::Kind> = None;
        true
    }
}

fn main() {}
