//! The result of a failing call, given where it needs a trait that it does not implement.
//!
//! `App` lacks the field `name`, so both calls fail. Their result, a `Mark`, has no `Display`,
//! which is a mistake of its own that rustc reports on the whole call. The error on the result of
//! the generic function stands beside the missing field. For the provider's method, the tool reads
//! that error as the call's failure too, so it is dropped as a repeat.
//!
//! CGP error class: unsatisfied dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E002 CGP-E101 CGP-E102 CGP-E110

use core::fmt::Display;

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

fn greet_with<Context: CanGreet>(context: &Context) -> Mark {
    context.greet()
}

fn show<T: Display>(_value: T) {}

fn main() {
    let app = App {
        nmae: "Alice".to_owned(),
    };
    show(GreetName::greet(&app));
    show(greet_with(&app));
}
