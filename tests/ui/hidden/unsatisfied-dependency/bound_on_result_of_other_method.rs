//! A context that a method of another struct returns, passed to a function with a bound.
//!
//! `App` lacks the field `name` that its provider reads. `Server` is no context, so nothing has
//! to be wired there. Today the output blames it all the same, and asks to wire
//! `GreeterComponent` on `Server`.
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

pub struct Server {
    pub app: App,
}

impl Server {
    pub fn app(&self) -> &App {
        &self.app
    }
}

pub fn run(server: &Server) -> String {
    greet_all(server.app())
}

fn main() {}
