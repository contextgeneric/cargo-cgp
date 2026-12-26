//! A wiring key that misspells its component, on a context that is then called.
//!
//! `GreeterComponet` lacks an `n`. rustc's `E0425` names the similar struct and offers the edit. It
//! also suggests a type parameter, which does not fit a wiring key. The call then overflows
//! (`E0275`) on `Person: CanGreet`, only because the entry has no key.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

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
