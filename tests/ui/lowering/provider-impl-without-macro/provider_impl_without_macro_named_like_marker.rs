//! Provider impls without `#[cgp_provider]`, for a type that also lacks a trait of its own.
//!
//! `Wrap` needs `Clone` of its argument, which neither `Mail` nor `IsProviderForMail` has, so each
//! impl has two mistakes at one place: the missing macro, and the argument. The second one's
//! message names `IsProviderForMail`, whose name starts with that of the marker trait
//! `IsProviderFor`, and it is not about the marker. Both impls must show both errors.
//!
//! CGP error class: provider impl without its macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/provider-impl-without-macro.md).

//@quality: acceptable
//@codes: CGP-E039

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

pub struct Wrap<T: Clone>(pub T);

pub struct Mail;

impl<Context> Greeter<Context> for Wrap<Mail> {
    fn greet(_context: &Context) {}
}

pub struct IsProviderForMail;

impl<Context> Greeter<Context> for Wrap<IsProviderForMail> {
    fn greet(_context: &Context) {}
}

fn main() {}
