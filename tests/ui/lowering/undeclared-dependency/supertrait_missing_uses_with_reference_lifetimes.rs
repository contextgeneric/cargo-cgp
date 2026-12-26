//! Requirements over references and trait objects, whose lifetimes the declaration has to name.
//!
//! The provider names the lifetimes of its component `'s` and `'t`. `#[uses(TagFor<&'s K>)]`
//! compiles, and `#[uses(TagFor<&K>)]` gives an `E0637`. The `[CGP-E036]` leaves out the lifetime
//! of each reference and of each trait object, also `'static`. A function's own reference, as in
//! `fn(&u8) -> &u8`, needs no name. With two arguments, it needs the `for<'x>` that the component
//! writes, which is left out too.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E036

use cgp::prelude::*;

pub trait TagFor<T: ?Sized> {}

pub trait Local {}

#[cgp_component(Keeper)]
#[extend(TagFor<&'a K>, TagFor<(&'a mut K, Vec<&'b K>)>, TagFor<Box<dyn Local + 'a>>)]
pub trait CanKeep<'a, 'b, K: 'a + 'b> {
    fn keep(&self, first: &'a K, second: &'b K);
}

#[cgp_impl(new KeepNothing)]
impl<'s, 't, K: 's + 't> Keeper<'s, 't, K> {
    fn keep(&self, _first: &'s K, _second: &'t K) {}
}

#[cgp_component(Caller)]
#[extend(TagFor<&'static str>, TagFor<fn(&u8) -> &u8>, TagFor<for<'x> fn(&'x u8, &u8) -> &'x u8>)]
pub trait CanCall {
    fn call(&self);
}

#[cgp_impl(new CallNothing)]
impl Caller {
    fn call(&self) {}
}

fn main() {}
