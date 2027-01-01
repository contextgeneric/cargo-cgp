//! A wiring table for a context whose name is misspelled.
//!
//! The first table names `Ap`, which nothing declares, in place of `App`. The tool leaves rustc's
//! error, which suggests `App`. The name must not read as an undeclared provider, although each
//! entry of the table writes an impl for `Ap` that resembles a `#[cgp_impl]` header. The second
//! table wires a component to `Ap`, and that value keeps an error of its own, `[CGP-E043]`.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E043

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
