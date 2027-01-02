//! A call of a wired component whose table also has a key that does not resolve.
//!
//! `App` wires `GreeterComponent` to `GreetName`, and lacks the field `name` that this provider
//! reads. The key `LostComponent` can stand for any key, so the compiler finds two entries for
//! `GreeterComponent` and answers for neither. The tool reads the entry that resolves, so the
//! output has the error on the key, and the missing field at the call.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E110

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
