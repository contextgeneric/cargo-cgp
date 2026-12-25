//! A hand-written wrapper impl on a foreign type that holds the context, whose supertrait reaches
//! the failing CGP consumer trait through two blanket impls, one below the other.
//!
//! `Box<App>` has the main routes when it has the greeting's route, which needs `App` to greet, and
//! `App` lacks the field that its greeter reads. The wrapper-chain anchor descends both impls, so
//! the tree lists the two route traits in the order the program nests them, above the consumer
//! trait.
//!
//! See cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/anchors.md.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E101 CGP-E102 CGP-E104 CGP-E110

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetByName)]
impl Greeter {
    fn greet(&self, #[implicit] name: &str) -> String {
        format!("Hello, {name}!")
    }
}

// The mistake: `App` has no `name` field.
#[derive(HasField)]
pub struct App {
    pub age: u8,
}

delegate_components! {
    App {
        GreeterComponent: GreetByName,
    }
}

pub trait CanAddGreetRoute {}

impl<Context: CanGreet> CanAddGreetRoute for Box<Context> {}

pub trait CanAddMainRoutes {}

impl<Context> CanAddMainRoutes for Box<Context> where Box<Context>: CanAddGreetRoute {}

pub trait CanAddRoutes: CanAddMainRoutes {}

impl CanAddRoutes for Box<App> {}

fn main() {}
