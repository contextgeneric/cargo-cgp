//! A wiring key that misspells its component, on a context that is then called.
//!
//! `GreeterComponet` lacks an `n`. The tool reports `[CGP-E042]`, with the edit that writes the
//! component's name, and without rustc's suggestion of a type parameter, which does not fit a
//! wiring key. The call overflows (`E0275`) on `Person: CanGreet` only because the entry has no
//! key, so the tool drops that error.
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
        GreeterComponet: GreetHello,
    }
}

fn main() {
    Person.greet();
}
