//! An error over every lifetime, whose `for<'c>` has the name of a lifetime of the provider.
//!
//! `#[uses(CanBorrow<'c>)]` and `#[uses(for<'b> CanPair<'b, 'c>)]` declare their traits for the
//! provider's own `'c` alone. The types need `for<'c> CanBorrow<'c>` and
//! `for<'c> CanPair<'static, 'c>`, which neither declaration gives. rustc's errors on them stay,
//! beside the `[CGP-E036]`s and for `KeepDeclared` alone.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E036

use cgp::prelude::*;

pub trait CanBorrow<'a> {}

pub trait CanPair<'a, 'b> {}

pub struct Always<T: for<'c> CanBorrow<'c>>(pub T);

pub struct Half<T: for<'c> CanPair<'static, 'c>>(pub T);

#[cgp_component(Keeper)]
#[extend(CanBorrow<'c>)]
pub trait CanKeep<'c> {
    type Output;

    fn keep(&self, value: &'c str);
}

#[cgp_impl(new KeepAlways)]
impl<'c> Keeper<'c> {
    type Output = Option<Always<Self>>;

    fn keep(&self, _value: &'c str) {}
}

#[cgp_impl(new KeepDeclared)]
#[uses(CanBorrow<'c>)]
impl<'c> Keeper<'c> {
    type Output = Option<Always<Self>>;

    fn keep(&self, _value: &'c str) {}
}

#[cgp_component(Holder)]
#[extend(for<'b> CanPair<'b, 'c>)]
pub trait CanHold<'c> {
    type Output;

    fn hold(&self, value: &'c str);
}

#[cgp_impl(new HoldHalf)]
impl<'c> Holder<'c> {
    type Output = Option<Half<Self>>;

    fn hold(&self, _value: &'c str) {}
}

fn main() {}
