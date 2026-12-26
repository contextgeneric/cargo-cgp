//! A consumer method called through its trait's path, on a borrowed struct literal.
//!
//! `App` lacks the field `name`. The output names that field on `App`. The provider's body makes a
//! `Mark`, which is shorter than the literal and is not taken for the context.
//!
//! CGP error class: unsatisfied dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E110

use cgp::prelude::*;

pub struct Mark;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> Mark;
}

#[cgp_impl(new GreetName)]
impl Greeter {
    fn greet(&self, #[implicit] name: &str) -> Mark {
        println!("Hello, {name}!");
        Mark
    }
}

#[derive(HasField)]
pub struct App {
    pub nmae: String,
}

delegate_components! {
    App {
        GreeterComponent: GreetName,
    }
}

fn main() {
    let _ = CanGreet::greet(&App {
        nmae: "Alice".to_owned(),
    });
}
