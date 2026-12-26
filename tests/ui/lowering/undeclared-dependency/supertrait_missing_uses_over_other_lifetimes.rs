//! Requirements over every lifetime, in providers that need the same trait for other lifetimes too.
//!
//! `#[uses(for<'b> CanBorrow<'b>)]` declares the trait for `'static`, for a lifetime of the
//! provider, and for a `for<'c>` under another name. It also brings along `HasErrorType`, a
//! supertrait of `CanLend`. rustc reports each need by itself, and none of them needs a second
//! declaration. `CanLend` holds for each type with `CanBorrow`, and its requirement is reported as
//! `CanLend` all the same.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E036

use cgp::prelude::*;

pub trait CanBorrow<'a> {}

pub trait CanLend<'a> {}

impl<'a, T: CanBorrow<'a>> CanLend<'a> for T {}

pub trait CanFail<'a>: HasErrorType {}

pub trait CanPair<'a, 'b> {}

pub struct Once<T: CanBorrow<'static>>(pub T);

pub struct Always<T: for<'c> CanBorrow<'c>>(pub T);

pub struct Paired<'a, T: for<'c> CanPair<'c, 'a>>(pub &'a u8, pub T);

#[cgp_component(Greeter)]
#[extend(for<'b> CanBorrow<'b>)]
pub trait CanGreet<'a, T> {
    type Output;

    fn greet(&self, value: &'a T);
}

#[cgp_impl(new GreetOnce)]
impl<'text, T> Greeter<'text, T> {
    type Output = Option<Once<Self>>;

    fn greet(&self, _value: &'text T) {}
}

#[cgp_impl(new GreetAlways<Item>)]
impl<'text, Item, T> Greeter<'text, T> {
    type Output = Option<Always<Self>>;

    fn greet(&self, _value: &'text T) {
        let _once: Option<Once<Self>> = None;
    }
}

#[cgp_component(Pairer)]
#[extend(for<'x, 'y> CanPair<'x, 'y>)]
pub trait CanJoin<'a> {
    fn join(&self, text: &'a str);
}

#[cgp_impl(new JoinWithin)]
impl<'text> Pairer<'text> {
    fn join(&self, _text: &'text str) {
        let _paired: Option<Paired<'static, Self>> = None;
    }
}

#[cgp_component(Failer)]
#[extend(for<'b> CanFail<'b>)]
pub trait CanStop {
    fn stop(&self);
}

#[cgp_impl(new StopOnError)]
impl Failer {
    fn stop(&self) {
        let _error: Option<<Self as HasErrorType>::Error> = None;
    }
}

#[cgp_component(Lender)]
#[extend(for<'b> CanLend<'b>)]
pub trait CanOffer {
    fn offer(&self);
}

#[cgp_impl(new OfferNothing)]
impl Lender {
    fn offer(&self) {}
}

fn main() {}
