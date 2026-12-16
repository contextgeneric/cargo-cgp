//! A bare owned `#[implicit]` `String` argument read through `CopyField`.
//!
//! A bare owned implicit argument now reads through `CopyField`, whose `ValueGetter` impl requires
//! the context's concrete field type to be `Copy`. `App` has the `name: String` field the argument
//! names, so the missing requirement is `String: Copy`, which reaches the failure through the
//! provider check rather than a missing `HasField` bound.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E101 CGP-E102 CGP-E104 CGP-E117

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetOwned)]
impl Greeter {
    fn greet(&self, #[implicit] name: String) -> String {
        format!("Hello, {name}!")
    }
}

#[derive(HasField)]
pub struct App {
    pub name: String,
}

delegate_components! {
    App {
        GreeterComponent: GreetOwned,
    }
}

check_components! {
    App {
        GreeterComponent,
    }
}

fn main() {}
