//! Definitions that write one unimported abstract type both as `Error` and as `Self::Error`.
//!
//! No requirement names the type here, apart from the last provider's. The two forms stand in the
//! signature and the body of a `#[cgp_fn]`, in a provider's method, header, and `where` clause, in
//! a component, and in a getter trait. One import on each definition fixes both forms. The tool
//! reports `Self::Error` as `[CGP-E035]`, and the bare `Error` keeps rustc's `E0425` beside it,
//! with its wrong suggestion of `std::error::Error`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E035

use cgp::prelude::*;

#[cgp_fn]
pub fn load_text(&self) -> Result<String, Error> {
    let _error: Option<Self::Error> = None;
    Ok(String::new())
}

#[cgp_fn]
pub fn load_more(&self) -> Result<String, Self::Error> {
    let _error: Option<Error> = None;
    Ok(String::new())
}

#[cgp_component(Checker)]
pub trait CanCheck<T> {
    fn check(&self, value: &T) -> bool;
}

#[cgp_impl(new CheckInMethod)]
impl Checker<u8> {
    fn check(&self, _value: &u8) -> bool {
        let _first: Option<Self::Error> = None;
        let _second: Option<Error> = None;
        true
    }
}

#[cgp_impl(new CheckInHeader)]
impl Checker<Error> {
    fn check(&self, _value: &Self::Error) -> bool {
        true
    }
}

#[cgp_impl(new CheckInBound<P>)]
impl<P> Checker<P>
where
    Error: Clone,
{
    fn check(&self, _value: &P) -> bool {
        let _error: Option<Self::Error> = None;
        true
    }
}

#[cgp_component(Loader)]
pub trait CanLoad {
    fn load(&self) -> Result<u8, Error>;

    fn last_error(&self) -> Self::Error;
}

#[cgp_auto_getter]
pub trait HasFailures {
    fn first_failure(&self) -> &Error;

    fn last_failure(&self) -> &Self::Error;
}

#[cgp_component(Sender)]
#[use_type(HasErrorType.Error)]
pub trait CanSend<T> {
    fn send(&self, value: &T) -> Result<u8, Error>;
}

#[cgp_impl(new SendInHeader)]
impl Sender<Self::Error> {
    fn send(&self, _value: &Error) -> Result<u8, Error> {
        Ok(0)
    }
}

fn main() {}
