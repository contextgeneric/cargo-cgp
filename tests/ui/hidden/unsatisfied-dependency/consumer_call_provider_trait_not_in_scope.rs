//! A consumer method called in a module that imports the consumer trait and not the provider trait.
//!
//! `GreetHello` needs the field `name`, which `App` lacks. rustc then says that no method is found,
//! and lists the traits that declare one. The output must name the field, as it does where
//! `Greeter` is imported too.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E110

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
