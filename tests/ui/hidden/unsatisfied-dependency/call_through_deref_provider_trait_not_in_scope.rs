//! A consumer method called on a type that dereferences to a context.
//!
//! `Guard` wires nothing and dereferences to `App`, whose provider needs the field `name` that
//! `App` lacks. The call means the trait of `App`. The tool keeps rustc's error, which finds no
//! method and never names the field. The output must not ask to wire `Guard`.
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

use core::ops::Deref;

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

pub struct Guard {
    pub app: App,
}

impl Deref for Guard {
    type Target = App;

    fn deref(&self) -> &App {
        &self.app
    }
}

fn main() {
    let guard = Guard {
        app: App { age: 1 },
    };
    guard.greet();
}
