//! Wiring keys close to the name of a component, in the places where the edit differs.
//!
//! `Person` misspells a component that is not in scope, and a macro of the program writes the
//! misspelled key of `Robot`. The edit alone would not repair the first, and an editor cannot make
//! the second, so the `[CGP-E042]` of each names the component in a help. The key of `Crowd` is the
//! name of a struct that is not imported, `parts::WelcomeComponent`, which only looks like
//! `WelcomerComponent`. The import that rustc suggests is its fix, so its `E0425` stays.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E042

use cgp::prelude::*;

pub mod parts {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self);
    }

    #[cgp_impl(new GreetHello)]
    impl Greeter {
        fn greet(&self) {}
    }

    pub struct WelcomeComponent;
}

#[cgp_component(Welcomer)]
pub trait CanWelcome {
    fn welcome(&self);
}

#[cgp_impl(new WelcomeAll)]
impl Welcomer {
    fn welcome(&self) {}
}

pub struct Person;

delegate_components! {
    Person {
        GreeterComponet: parts::GreetHello,
    }
}

macro_rules! wire_welcome {
    ($context:ident) => {
        delegate_components! {
            $context {
                WelcomerComponet: WelcomeAll,
            }
        }
    };
}

pub struct Robot;

wire_welcome!(Robot);

pub struct Crowd;

delegate_components! {
    Crowd {
        WelcomeComponent: WelcomeAll,
    }
}

fn main() {}
