//! A wiring key that misspells a component which the same context wires already, by a provider that
//! leads back to itself.
//!
//! The entry `GreeterComponent: UseContext` makes the call of `greet` a cycle of its own, which the
//! misspelled key beside it does not explain. The tool therefore keeps the `[CGP-E020]`.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E020

use cgp::core::component::UseContext;
use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

pub struct Person;

delegate_components! {
    Person {
        GreeterComponent: UseContext,
        GreeterComponet: GreetHello,
    }
}

fn main() {
    Person.greet();
}
