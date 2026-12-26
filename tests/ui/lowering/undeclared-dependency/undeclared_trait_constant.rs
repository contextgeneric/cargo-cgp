//! Bodies that read the constant of a trait that they do not declare.
//!
//! `doubled_limit` reads `Self::LIMIT` without `#[uses(CanLimit)]`, and `CheckInner` reads the
//! constant of an inner provider without `#[use_provider]`. The tool looks for the functions of a
//! name alone, so rustc's `E0599`s stay, which name the generated `__Context__`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_component(Limiter)]
pub trait CanLimit {
    const LIMIT: u32;
}

#[cgp_component(Checker)]
pub trait CanCheck {
    fn check(&self, value: u32) -> bool;
}

#[cgp_fn]
pub fn doubled_limit(&self) -> u32 {
    Self::LIMIT * 2
}

#[cgp_impl(new CheckInner<Inner>)]
impl<Inner> Checker {
    fn check(&self, value: u32) -> bool {
        value < Inner::LIMIT
    }
}

fn main() {}
