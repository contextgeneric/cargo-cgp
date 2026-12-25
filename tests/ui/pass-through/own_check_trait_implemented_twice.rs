//! The program's own check traits, each implemented twice for one context.
//!
//! A check trait has `CanUseComponent` as a supertrait, as the ones that `check_components!`
//! generates have. No check table is at fault here, so each `E0119` between the two impls must stay
//! exactly as rustc prints it. The check trait of `App` has no parameters, where a generated one
//! takes the component and its parameters. The one of `Shop` takes both. A macro of the program's
//! own writes the impls for `Mall`, and one named `check_components!` those for `Kiosk`.
//!
//! CGP error class: none; plain Rust the tool passes through.

use cgp::core::component::CanUseComponent;
use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) -> String {
        "hello".to_owned()
    }
}

pub struct App;

pub struct Shop;

pub struct Mall;

pub struct Kiosk;

delegate_components! {
    App {
        GreeterComponent: GreetHello,
    }
}

delegate_components! {
    Shop {
        GreeterComponent: GreetHello,
    }
}

delegate_components! {
    Mall {
        GreeterComponent: GreetHello,
    }
}

delegate_components! {
    Kiosk {
        GreeterComponent: GreetHello,
    }
}

pub trait CheckGreeter: CanUseComponent<GreeterComponent> {}

pub trait CheckComponent<Component, Params>: CanUseComponent<Component, Params> {}

// MISTAKE: the program implements the check of `App` twice.
impl CheckGreeter for App {}

impl CheckGreeter for App {}

// MISTAKE: the program implements the check of `Shop` twice.
impl CheckComponent<GreeterComponent, ()> for Shop {}

impl CheckComponent<GreeterComponent, ()> for Shop {}

macro_rules! check_greeter {
    ($($context:ty),*) => {
        $(impl CheckGreeter for $context {})*
    };
}

// MISTAKE: the program's macro implements the check of `Mall` twice.
check_greeter!(Mall, Mall);

mod kiosk {
    use super::{CheckComponent, GreeterComponent, Kiosk};

    macro_rules! check_components {
        ($context:ty { $($component:ty),* }) => {
            $(impl CheckComponent<$component, ()> for $context {})*
        };
    }

    // MISTAKE: the program's macro implements the check of `Kiosk` twice.
    check_components! {
        Kiosk { GreeterComponent, GreeterComponent }
    }
}

fn main() {}
