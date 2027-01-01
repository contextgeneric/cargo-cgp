//! A context in a field of a struct that only holds it, passed to a function with a bound.
//!
//! `App` lacks the field `name` that its provider reads. The output is a `[CGP-E002]` on the
//! provider of `App`, and a label below it has the field. It does not ask for wiring on
//! `Server`, which is no context.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: usability
//@codes: CGP-E002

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

pub struct Server {
    pub app: App,
}

pub fn run(server: &Server) -> String {
    greet_all(&server.app)
}

fn main() {}
