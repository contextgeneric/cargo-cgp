//! Providers that declare none of the requirements that their components write in a `where` clause,
//! as a supertrait, and in `#[extend]`.
//!
//! `GreetHello` gets one `[CGP-E036]` that lists the bound of the `where` clause first, then the
//! supertrait, and the one of `#[extend]` last, which is the order of the generated provider trait.
//! `CanWave` writes `HasName` in all three places, and the message on `WaveHello` and its help name
//! it three times.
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

#[cgp_auto_getter]
pub trait HasAge {
    fn age(&self) -> &u8;
}

#[cgp_auto_getter]
pub trait HasTag {
    fn tag(&self) -> &u16;
}

#[cgp_component(Greeter)]
#[extend(HasName)]
pub trait CanGreet: HasAge
where
    Self: HasTag,
{
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

#[cgp_component(Waver)]
#[extend(HasName)]
pub trait CanWave: HasName
where
    Self: HasName,
{
    fn wave(&self);
}

#[cgp_impl(new WaveHello)]
impl Waver {
    fn wave(&self) {}
}

fn main() {}
