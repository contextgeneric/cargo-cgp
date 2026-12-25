//! A hand-written wrapper impl on a foreign type that holds the context, whose trait has two
//! supertraits that each reach another failing CGP consumer trait.
//!
//! `Box<App>` has the two route traits through blanket impls, each of which needs a consumer trait
//! of `App`, and `App` lacks the field that each provider reads. The wrapper-chain anchor descends
//! both supertraits of `CanAddRoutes` and merges what it reaches: one block lists both missing
//! fields, and its tree branches below `CanAddRoutes`.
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

#[cgp_component(FarewellSayer)]
pub trait CanSayFarewell {
    fn say_farewell(&self) -> String;
}

#[cgp_impl(new GreetByName)]
impl Greeter {
    fn greet(&self, #[implicit] name: &str) -> String {
        format!("Hello, {name}!")
    }
}

#[cgp_impl(new SayFarewellByTitle)]
impl FarewellSayer {
    fn say_farewell(&self, #[implicit] title: &str) -> String {
        format!("Goodbye, {title}!")
    }
}

// Both mistakes: `App` has neither the `name` nor the `title` field.
#[derive(HasField)]
pub struct App {
    pub age: u8,
}

delegate_components! {
    App {
        GreeterComponent: GreetByName,
        FarewellSayerComponent: SayFarewellByTitle,
    }
}

pub trait CanAddGreetRoute {}

impl<Context: CanGreet> CanAddGreetRoute for Box<Context> {}

pub trait CanAddFarewellRoute {}

impl<Context: CanSayFarewell> CanAddFarewellRoute for Box<Context> {}

pub trait CanAddRoutes: CanAddGreetRoute + CanAddFarewellRoute {}

impl CanAddRoutes for Box<App> {}

fn main() {}
