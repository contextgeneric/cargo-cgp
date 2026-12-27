//! A call of a wired component whose table also has a key that does not resolve.
//!
//! `App` wires `GreeterComponent` to `GreetName`, and lacks the field `name` that this provider
//! reads. The key `LostComponent` can stand for any key, so the compiler finds two entries for
//! `GreeterComponent` and answers for neither. The output has the error on the key and rustc's own
//! error on the call, and does not say that `GreeterComponent` is not wired. The missing field
//! shows once the key is right.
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
