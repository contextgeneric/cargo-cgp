//! A consumer trait required by a struct's bound, built with a context whose wiring misses the
//! field the provider reads.
//!
//! The root cause is the missing `name` field on `App`, and `Holder` only passes the requirement
//! on. The by-consumer anchor types both `app` and `Holder(app)` at the error's span, and tries the
//! innermost, `app`, first. The block leads with ``[CGP-E001] missing field `name` on `App` ``.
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

pub struct Holder<T: CanGreet>(pub T);

#[derive(HasField)]
pub struct App {
    pub label: String,
}

delegate_components! {
    App {
        GreeterComponent: GreetHello,
    }
}

fn main() {
    let app = App { label: String::new() };
    let _holder = Holder(app);
}
