//! A call of a component that is not wired, on a context whose table has a key that does not
//! resolve.
//!
//! The key may be meant for `GreeterComponent`, so its own error comes first. The tool keeps
//! rustc's error on the call, which asks for `IsProviderFor` on a type error and does not say that
//! the table has no entry for `GreeterComponent`.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetName)]
impl Greeter {
    fn greet(&self, #[implicit] name: &str) {
        println!("Hello, {name}!");
    }
}

pub struct App;

delegate_components! {
    App {
        LostComponent: GreetName,
    }
}

fn main() {
    App.greet();
}
