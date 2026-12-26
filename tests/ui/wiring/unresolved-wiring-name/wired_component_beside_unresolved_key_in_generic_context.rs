//! A call of a wired component on a generic context whose table also has a key that does not
//! resolve.
//!
//! `App<T>` wires `GreeterComponent` to `GreetName`, and lacks the field `name` that this provider
//! reads. The tool says that `GreeterComponent` is not wired on `App<u8>`, and does not name the
//! field.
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
pub struct App<T> {
    pub age: T,
}

delegate_components! {
    <T> App<T> {
        LostComponent: GreetName,
        GreeterComponent: GreetName,
    }
}

fn main() {
    App { age: 1_u8 }.greet();
}
