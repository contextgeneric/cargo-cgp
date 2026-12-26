//! A consumer method called in a module that imports the consumer trait and not the provider trait.
//!
//! `GreetHello` needs the field `name`, which `App` lacks. The compiler then says that no method is
//! found, and the tool keeps that error, which never names the field. With `Greeter` in scope, the
//! same call gets a `[CGP-E001]` that does.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/hidden-root-cause.md.

//@quality: hidden
//@codes: none

pub mod greeting {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    #[cgp_impl(new GreetHello)]
    impl Greeter {
        fn greet(&self, #[implicit] name: &str) -> String {
            format!("hello {name}")
        }
    }
}

pub mod app {
    use cgp::prelude::*;

    use crate::greeting::{GreetHello, GreeterComponent};

    #[derive(HasField)]
    pub struct App {
        pub title: String,
    }

    delegate_components! {
        App {
            GreeterComponent: GreetHello,
        }
    }
}

fn main() {
    use greeting::CanGreet;

    let app = app::App {
        title: String::new(),
    };
    let _ = app.greet();
}
