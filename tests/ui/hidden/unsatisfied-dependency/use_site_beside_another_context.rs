//! A consumer method called on a field access, beside another context with wiring of its own.
//!
//! The use-site anchor re-checks the components that `App` wires, and reports the field that
//! `GreetName` misses. `Other` wires `FarewellComponent`, which `App` does not. The block names no
//! `CanFarewell`, since only the entries of `App` are re-checked.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E110

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_component(Farewell)]
pub trait CanFarewell {
    fn farewell(&self) -> String;
}

#[cgp_impl(new GreetName)]
impl Greeter {
    fn greet(&self, #[implicit] name: &str) -> String {
        name.to_owned()
    }
}

#[cgp_impl(new SayBye)]
impl Farewell {
    fn farewell(&self) -> String {
        "bye".to_owned()
    }
}

#[derive(HasField)]
pub struct App {
    pub other: String,
}

delegate_components! {
    App {
        GreeterComponent: GreetName,
    }
}

pub struct Other;

delegate_components! {
    Other {
        FarewellComponent: SayBye,
    }
}

pub struct Holder {
    pub app: App,
}

fn main() {
    let holder = Holder { app: App { other: String::new() } };
    let _ = holder.app.greet();
}
