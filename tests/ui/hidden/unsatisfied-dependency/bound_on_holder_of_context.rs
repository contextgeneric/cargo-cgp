//! A variable whose type holds the context, passed to a function with a bound.
//!
//! `Held<T>` has the trait `Wrapped` where `T` has `CanGreet`. `App` lacks the field `name` that
//! its provider reads, so `Held<App>` lacks `Wrapped`. The output is a `[CGP-E002]` on the provider
//! of `App`, and a label below it has the field. It does not ask for wiring on `Held<App>`, which
//! is no context.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: hidden
//@codes: CGP-E001 CGP-E101 CGP-E113

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self, #[implicit] name: &str) -> String {
        format!("Hello, {name}!")
    }
}

#[derive(HasField)]
pub struct App {
    pub label: String,
}

delegate_components! {
    App {
        GreeterComponent: GreetHello,
    }
}

pub struct Held<T>(pub T);

pub trait Wrapped {
    fn unwrapped(&self) -> String;
}

impl<T: CanGreet> Wrapped for Held<T> {
    fn unwrapped(&self) -> String {
        self.0.greet()
    }
}

pub fn show<T: Wrapped>(value: &T) -> String {
    value.unwrapped()
}

pub fn run(held: &Held<App>) -> String {
    show(held)
}

fn main() {}
