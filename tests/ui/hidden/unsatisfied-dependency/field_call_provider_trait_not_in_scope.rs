//! A consumer method called on a field that holds the context, where the provider trait is not
//! imported.
//!
//! `App` lacks the field `name` that `GreetHello` reads. rustc says that no method is found. The
//! tool reads the context off the receiver for such an error, and a field access has no type that
//! it can read. It keeps rustc's error, which never names the field. With `Greeter` imported, the
//! same call gets a `[CGP-E001]` that does.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/hidden-root-cause.md

//@quality: hidden
//@codes: none

pub mod greeting {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self);
    }

    #[cgp_impl(new GreetHello)]
    impl Greeter {
        fn greet(&self, #[implicit] name: &str) {
            println!("Hello, {name}!");
        }
    }
}

use cgp::prelude::*;

use crate::greeting::{CanGreet, GreetHello, GreeterComponent};

#[derive(HasField)]
pub struct App {
    pub age: u8,
}

delegate_components! {
    App {
        GreeterComponent: GreetHello,
    }
}

pub struct Server {
    pub app: App,
}

impl Server {
    pub fn run(&self) {
        self.app.greet();
    }
}

fn main() {}
