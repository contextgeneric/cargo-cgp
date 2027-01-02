//! A wiring key that misspells a component beside the entry with the right key.
//!
//! `GreeterComponet` is the `[CGP-E042]`. The entry `GreeterComponent: GreetHello` works, so
//! nothing else is wrong. Correcting the key would wire the component twice, which is a conflict,
//! so the help names the component without an edit.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E042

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
        GreeterComponent: GreetHello,
        GreeterComponet: GreetHello,
    }
}

fn main() {
    Person.greet();
}
