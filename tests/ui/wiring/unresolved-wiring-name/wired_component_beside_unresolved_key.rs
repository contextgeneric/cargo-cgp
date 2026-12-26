//! A call of a wired component whose table also has a key that does not resolve.
//!
//! `App` wires `GreeterComponent` to `GreetName`, and lacks the field `name` that this provider
//! reads. The tool says that `GreeterComponent` is not wired, and its `help` asks to wire it. The
//! missing field is not named. Without the entry for `LostComponent`, the output names the field.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/hidden-root-cause.md

//@quality: hidden
//@codes: CGP-E001 CGP-E101 CGP-E113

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

#[derive(HasField)]
pub struct App {
    pub age: u8,
}

delegate_components! {
    App {
        LostComponent: GreetName,
        GreeterComponent: GreetName,
    }
}

fn main() {
    App { age: 1 }.greet();
}
