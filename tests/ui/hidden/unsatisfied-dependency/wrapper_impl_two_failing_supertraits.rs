//! A hand-written wrapper impl on a context, whose trait has two CGP consumer traits as supertraits
//! that both fail, each for a cause of its own.
//!
//! `App` wires the greeter and the farewell, and lacks the field that each provider reads. The impl
//! of `CanMeet` for `App` needs both consumer traits, so the impl-site anchor walks each unmet
//! supertrait and merges what the two walks find: one block lists both missing fields, and its tree
//! branches below `CanMeet`. A cause of one supertrait alone would leave the other mistake out.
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

pub trait CanMeet: CanGreet + CanSayFarewell {}

impl CanMeet for App {}

fn main() {}
