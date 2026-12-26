//! Names that the tool does not place in the wiring, on contexts that are then called.
//!
//! `Person` and `Robot` name a key and a provider through the module `parts`, which has neither.
//! `Crowd` misspells the provider inside `GreetTwice`. rustc's `E0425` on each has the edit that
//! repairs it. Each call also overflows (`E0275`), only because the entry has no key or no whole
//! provider. The tool does not know the entry of these names, so the overflows stay.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

pub mod parts {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self);
    }

    #[cgp_impl(new GreetHello)]
    impl Greeter {
        fn greet(&self) {}
    }

    #[cgp_impl(new GreetTwice<Inner>)]
    #[use_provider(Inner: Greeter)]
    impl<Inner> Greeter {
        fn greet(&self) {
            Inner::greet(self);
            Inner::greet(self);
        }
    }
}

use parts::{CanGreet, GreetHello, GreetTwice, GreeterComponent};

pub struct Person;

delegate_components! {
    Person {
        parts::GreeterComponet: GreetHello,
    }
}

pub struct Robot;

delegate_components! {
    Robot {
        GreeterComponent: parts::GreetHallo,
    }
}

pub struct Crowd;

delegate_components! {
    Crowd {
        GreeterComponent: GreetTwice<GreetHallo>,
    }
}

fn main() {
    Person.greet();
    Robot.greet();
    Crowd.greet();
}
