//! A function with a bound on a consumer trait, called with a variable that has a longer name than
//! the type that the trait's method returns.
//!
//! `App` lacks the field `name`. The tool names `Mark`, the type that the method returns, as the
//! context that is not wired. With a variable named `app`, the output names the missing field on
//! `App`.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/hidden-root-cause.md

//@quality: hidden
//@codes: CGP-E001 CGP-E101 CGP-E113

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
