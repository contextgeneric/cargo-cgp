//! Definitions inside the body of a provider that lack the import of an abstract type too.
//!
//! An import on the outer provider does not reach a `Self::Error` of the inner definition, and one
//! on the inner definition does not reach the outer provider. So each of them gets a `[CGP-E035]`
//! of its own. The bare `Error` of an outer provider keeps rustc's `E0425` beside the report on the
//! inner one, since no requirement of its own names the type.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E035

use cgp::prelude::*;

#[cgp_component(Checker)]
pub trait CanCheck {
    fn check(&self) -> bool;
}

#[cgp_impl(new CheckBoth)]
impl Checker {
    fn check(&self) -> bool {
        #[cgp_impl(new CheckInside)]
        impl Checker {
            fn check(&self) -> bool {
                let _inner: Option<Self::Error> = None;
                true
            }
        }
        let _outer: Option<Self::Error> = None;
        true
    }
}

#[cgp_impl(new CheckBare)]
impl Checker {
    fn check(&self) -> bool {
        #[cgp_impl(new CheckInsideBare)]
        impl Checker {
            fn check(&self) -> bool {
                let _inner: Option<Self::Error> = None;
                true
            }
        }
        let _outer: Option<Error> = None;
        true
    }
}

#[cgp_impl(new CheckAroundFn)]
impl Checker {
    fn check(&self) -> bool {
        #[cgp_fn]
        fn inner_fn(&self) -> bool {
            let _inner: Option<Self::Error> = None;
            true
        }
        let _outer: Option<Self::Error> = None;
        true
    }
}

fn main() {}
