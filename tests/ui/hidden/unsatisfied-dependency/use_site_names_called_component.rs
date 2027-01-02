//! A method called on a field access, where the context wires a second component that fails.
//!
//! `App` lacks the field `name`, which the provider of `CanGreet` reads, and the field `parting`,
//! which the provider of `CanBidFarewell` reads. The program calls `greet` alone. Wiring is lazy,
//! so the second component is no error until something needs it.
//!
//! The call-site anchor does not type a field access. The use-site anchor reads the error instead,
//! and takes the context from the note at the definition of `App`. The method's name still says
//! which component the call needs, so the block names the field `name` and the chain of `CanGreet`,
//! and neither `parting` nor `CanBidFarewell`.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E110

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetWithName)]
impl Greeter {
    fn greet(&self, #[implicit] name: &str) -> String {
        format!("Hello, {name}!")
    }
}

#[cgp_component(Farewell)]
pub trait CanBidFarewell {
    fn farewell(&self) -> String;
}

#[cgp_impl(new FarewellWithParting)]
impl Farewell {
    fn farewell(&self, #[implicit] parting: &str) -> String {
        format!("Goodbye, and {parting}!")
    }
}

#[derive(HasField)]
pub struct App {
    pub age: u8,
}

delegate_components! {
    App {
        GreeterComponent: GreetWithName,
        FarewellComponent: FarewellWithParting,
    }
}

pub struct Holder {
    pub app: App,
}

fn main() {
    let holder = Holder { app: App { age: 8 } };

    let _ = holder.app.greet();
}
