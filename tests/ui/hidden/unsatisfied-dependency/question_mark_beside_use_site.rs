//! A `?` misuse of the program's own, beside a consumer call that fails.
//!
//! `App` has no `name` field, so `app.greet()` fails, which is `[CGP-E001]`. When such a call meets
//! `?`, rustc adds an `E0277` on the operator that restates the failure, and the tool drops it, as
//! `cascade_after_use_site` shows. The `?` here sits on another expression, in a function that
//! returns `()`. That mistake is separate from the failed call, so rustc's error for it stays.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E110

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
    pub port: String,
}

delegate_components! {
    App {
        GreeterComponent: GreetHello,
    }
}

pub fn greet_app(app: &App) -> String {
    app.greet()
}

pub fn print_port(app: &App) {
    let port = app.port.parse::<u16>()?;
    println!("{port}");
}

fn main() {}
