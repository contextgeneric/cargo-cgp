//! Requirements over every lifetime, each beside a `HasName` that the provider lacks too.
//!
//! The lifetimes stand among the arguments of the trait and in a reference, and one requirement has
//! two of them. The `[CGP-E036]` writes each with its `for<…>`, so the help compiles. `CanBow`
//! writes one requirement in its `where` clause and in `#[extend]`, and the report lists it once.
//! rustc's own errors on these requirements stay beside the reports.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E036

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasName {
    fn name(&self) -> &str;
}

pub trait TagFor<T: ?Sized> {}

pub trait CanPair<'a, 'b, T> {}

#[cgp_component(Greeter)]
#[extend(HasName, for<'x, 'y> CanPair<'x, 'y, &'x u8>, for<'b> TagFor<&'b str>)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

#[cgp_component(Bower)]
#[extend(HasName, for<'b> TagFor<&'b str>)]
pub trait CanBow
where
    Self: for<'b> TagFor<&'b str>,
{
    fn bow(&self);
}

#[cgp_impl(new BowHello)]
impl Bower {
    fn bow(&self) {}
}

fn main() {}
