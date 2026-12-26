//! A wiring key that misspells a component which the same context wires already, by an alias of the
//! component's key.
//!
//! The misspelled key is `[CGP-E042]`. The entry `Salute: UseContext` wires `GreeterComponent`, and
//! makes the call of `greet` a cycle of its own, which the key beside it does not explain. The tool
//! therefore keeps the `[CGP-E020]`.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E020 CGP-E042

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

pub type Salute = GreeterComponent;

pub struct Person;

delegate_components! {
    Person {
        GreeterComponet: GreetHello,
        Salute: UseContext,
    }
}

fn main() {
    Person.greet();
}
