//! The key of a component that is no abstract type, in a `type` statement.
//!
//! `App` wires a provider here, so it needs the entry `GreeterComponent: GreetHello` instead.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E063

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

pub struct App;

delegate_components! {
    App {
        type GreeterComponent = GreetHello;
    }
}

fn main() {}
