//! A call with a failing bound inside the call of another function.
//!
//! `App` lacks the field `name` that its provider reads. `Page` is only the type of the call
//! around it. Today the output blames that type, and asks to wire `GreeterComponent` on `Page`.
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

pub fn greet_all<Context: CanGreet>(context: &Context) -> String {
    context.greet()
}

pub struct Page {
    pub text: String,
}

pub fn render(text: String) -> Page {
    Page { text }
}

pub fn run(apps: &[App]) -> Page {
    render(greet_all(&apps[0]))
}

fn main() {}
