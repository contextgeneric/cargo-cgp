//! Requirements and providers that hold types of other modules.
//!
//! The tool writes each type by its own name, as `HasErrorTypeFor<Network>` and
//! `GreetWith<Inner, Circle>`. The first is an abstract type whose trait takes a parameter, so the
//! help declares it with `#[uses]` instead of importing it with `#[use_type]`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E036

use cgp::prelude::*;

#[cgp_type]
pub trait HasErrorTypeFor<Tag> {
    type Fault;
}

pub mod tags {
    pub struct Network;
}

#[cgp_component(Greeter)]
#[extend(HasErrorTypeFor<tags::Network>)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

#[cgp_auto_getter]
pub trait HasName {
    fn name(&self) -> &str;
}

pub mod shapes {
    pub struct Circle;
}

pub struct WaveWith<Inner, Shape>(pub core::marker::PhantomData<(Inner, Shape)>);

#[cgp_component(Waver)]
#[extend(HasName)]
pub trait CanWave {
    fn wave(&self);
}

#[cgp_impl(WaveWith<Inner, shapes::Circle>)]
impl<Inner> Waver {
    fn wave(&self) {}
}

fn main() {}
