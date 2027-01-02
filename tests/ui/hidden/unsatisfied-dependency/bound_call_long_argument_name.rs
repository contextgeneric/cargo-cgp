//! A function with a bound on a consumer trait, called with a variable that has a longer name than
//! the type that the trait's method returns.
//!
//! `App` lacks the field `name`. The output names that field on `App`, as it does for a variable
//! named `app`, and not `Mark`, the type that the method returns.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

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

pub fn greet_twice(greeter: &impl CanGreet) {
    greeter.greet();
    greeter.greet();
}

fn main() {
    let application = App {
        nmae: "Alice".to_owned(),
    };
    greet_twice(&application);
}
