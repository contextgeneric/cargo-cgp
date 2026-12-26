//! Getter traits over a type that requires `Copy` of its parameter, which the traits do not meet.
//!
//! rustc reports the type in the signature at the attribute too, and its note names the bound of
//! `Limits`. That error is not on the copy of a getter's return, so it stays. The errors on the
//! copies become a `[CGP-E071]` on `limit` and one on `text`.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.

//@quality: acceptable
//@codes: CGP-E071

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

#[cgp_auto_getter]
pub trait HasTextLimits {
    fn text_limits(&self) -> &Limits<String>;

    fn text(&self) -> String;
}

fn main() {}
