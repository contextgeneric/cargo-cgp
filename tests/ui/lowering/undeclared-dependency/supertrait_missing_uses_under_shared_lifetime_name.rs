//! A provider whose own lifetime has the name of the one in the requirement's `for<'b>`.
//!
//! The component requires `for<'b> TagFor<(&'b u8, &'a u8)>`, and the provider calls the
//! component's `'a` by the name `'b`. The `[CGP-E036]` writes both lifetimes as `'b`, in the
//! message and in the help. The declaration of the help does not compile. A right one gives the
//! binder another name, `#[uses(for<'c> TagFor<(&'c u8, &'b u8)>)]`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E036

use cgp::prelude::*;

pub trait TagFor<T> {}

#[cgp_component(Greeter)]
#[extend(for<'b> TagFor<(&'b u8, &'a u8)>)]
pub trait CanGreet<'a> {
    fn greet(&self, count: &'a u8);
}

#[cgp_impl(new GreetHello)]
impl<'b> Greeter<'b> {
    fn greet(&self, _count: &'b u8) {}
}

fn main() {}
