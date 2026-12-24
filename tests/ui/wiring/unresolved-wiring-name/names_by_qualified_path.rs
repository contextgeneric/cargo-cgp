//! A wiring key and a wiring value written by a path whose module lacks the name.
//!
//! `parts` declares neither `GreeterComponent` nor `LeaveNow`. The path is the program's own, so
//! rustc's `E0425`, which names the module, already says where the name is missing. The tool words
//! a name in a module only for a provider header, whose key the macro derives, and leaves these
//! two.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: none

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_component(Farewell)]
pub trait CanLeave {
    fn leave(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

pub mod parts {}

pub struct Person;

delegate_components! {
    Person {
        parts::GreeterComponent: GreetHello,
        FarewellComponent: parts::LeaveNow,
    }
}

fn main() {}
