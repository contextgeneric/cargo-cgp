//! A provider that reads a field of a context that is an enum.
//!
//! `GreetHello` reads the field `name` through the getter `HasName`. `Person` is an enum, which has
//! no field of its own, although its variant `Named` declares a `name`. The tool fails on such a
//! context: it asks for the position of a tuple field, which the compiler answers only for a struct
//! or a union. So it prints rustc's error as it is, with a note on its own internal error.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasName {
    fn name(&self) -> &str;
}

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
#[uses(HasName)]
impl Greeter {
    fn greet(&self) -> String {
        format!("Hello, {}!", self.name())
    }
}

pub enum Person {
    Named { name: String },
    Unnamed,
}

delegate_components! {
    Person {
        GreeterComponent: GreetHello,
    }
}

check_components! {
    Person {
        GreeterComponent,
    }
}

fn main() {}
