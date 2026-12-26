//! Errors on a bound with a lifetime that the declaration of the requirements leaves.
//!
//! The components require `for<'b> CanPair<'b, 'b>`, the trait for one lifetime twice, and
//! `CanBorrow<'static>`. A provider needs the first for two lifetimes, and the second for every
//! lifetime. Another one needs a second trait over every lifetime. A component requires a trait of
//! `&Self`, and a `#[cgp_fn]` has no component at all. rustc's error on each stays, since nothing
//! else would name it.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E036

use cgp::prelude::*;

pub trait CanBorrow<'a> {}

pub trait CanLend<'a> {}

pub trait CanPair<'a, 'b> {}

pub struct Lent<T: ?Sized + for<'b> CanLend<'b>>(pub PhantomData<T>);

pub struct Always<T: for<'b> CanBorrow<'b>>(pub T);

pub struct Paired<T: for<'c, 'd> CanPair<'c, 'd>>(pub T);

#[cgp_component(Greeter)]
#[extend(for<'b> CanPair<'b, 'b>, CanBorrow<'static>)]
pub trait CanGreet {
    type Output;

    fn greet(&self);
}

#[cgp_impl(new GreetPaired)]
impl Greeter {
    type Output = Option<Paired<Self>>;

    fn greet(&self) {}
}

#[cgp_impl(new GreetAlways)]
impl Greeter {
    type Output = Option<Always<Self>>;

    fn greet(&self) {}
}

#[cgp_impl(new GreetLent)]
impl Greeter {
    type Output = Option<Lent<Self>>;

    fn greet(&self) {}
}

#[cgp_component(Waver)]
pub trait CanWave
where
    for<'b> &'b Self: CanLend<'b>,
{
    fn wave(&self);
}

#[cgp_impl(new WaveHello)]
impl Waver {
    fn wave(&self) {}
}

#[cgp_fn]
pub fn hold(&self, _lent: Lent<Self>) {}

fn main() {}
