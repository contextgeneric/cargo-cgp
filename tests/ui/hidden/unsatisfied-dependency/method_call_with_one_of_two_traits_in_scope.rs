//! A method that two traits have, called where one of the traits is imported.
//!
//! The call can only mean `Greet`, which reads the field `nick` that `App` lacks. The tool keeps
//! rustc's error, which finds no method and lists both traits. The output should name the field
//! `nick`, and not the field `name` that `CanGreet` leads to.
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

    #[cgp_impl(new GreetName)]
    impl Greeter {
        fn greet(&self, #[implicit] name: &str) {
            println!("Hello, {name}!");
        }
    }
}

pub mod nicknames {
    use cgp::prelude::*;

    #[cgp_fn]
    pub fn greet(&self, #[implicit] nick: &str) {
        println!("Hi, {nick}!");
    }
}

use cgp::prelude::*;

use crate::greeting::{GreetName, GreeterComponent};

#[derive(HasField)]
pub struct App {
    pub age: u8,
}

delegate_components! {
    App {
        GreeterComponent: GreetName,
    }
}

fn main() {
    use nicknames::Greet;

    App { age: 1 }.greet();
}
