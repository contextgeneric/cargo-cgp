//! Getter traits over a type that requires `Copy` of its parameter, which the traits do not
//! declare.
//!
//! rustc reports `T: Copy` at the attribute for the type in the signature, and its note names the
//! bound of `Limits`. That error is not on the copy of a getter's return, so it stays. The error on
//! the copy in `limit` stands at the attribute too, and names no getter.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[derive(Clone, Copy)]
pub struct Limits<T: Copy>(pub T);

#[cgp_auto_getter]
pub trait HasOwnedLimits<T> {
    fn owned_limits(&self) -> Limits<T>;
}

#[cgp_auto_getter]
pub trait HasLimits<T> {
    fn limits(&self) -> &Limits<T>;

    fn limit(&self) -> T;
}

fn main() {}
