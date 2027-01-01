//! A wiring table for a context whose name is misspelled.
//!
//! The table names `Ap`, which nothing declares, in place of `App`. The tool takes the name for a
//! provider in the header of a `#[cgp_impl]`, and its `help` declares a provider of that name. The
//! second table wires a component to `Ap` too, and the error on that value is dropped as a
//! consequence of the first one.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: usability
//@codes: CGP-E038

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_component(Waver)]
pub trait CanWave {
    fn wave(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

#[cgp_impl(new WaveHand)]
impl Waver {
    fn wave(&self) {}
}

pub struct App;

pub struct Robot;

delegate_components! {
    Ap {
        GreeterComponent: GreetHello,
        WaverComponent: WaveHand,
    }
}

delegate_components! {
    Robot {
        GreeterComponent: Ap,
    }
}

fn main() {}
