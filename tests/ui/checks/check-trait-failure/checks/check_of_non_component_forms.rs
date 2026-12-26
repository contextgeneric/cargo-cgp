//! Check entries for types that are no component's key, in the forms that a table can write.
//!
//! `App` checks `NotAKey` at two parameters, and `Shop` its own type parameter, under a macro that
//! is imported by another name. `Mall` wires and checks `NotAKey` in one table. `Kiosk` checks the
//! provider `GreetHello` in place of the key that it is wired under. rustc's `E0277`s stay, which
//! name the generated bounds.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;
use cgp::prelude::check_components as confirm;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

pub struct NotAKey;

pub struct App;

check_components! {
    App {
        NotAKey: [u8, String],
    }
}

pub struct Shop<T>(pub T);

confirm! {
    <T> Shop<T> {
        T,
    }
}

pub struct Mall;

delegate_and_check_components! {
    Mall {
        NotAKey: GreetHello,
    }
}

pub struct Kiosk;

delegate_components! {
    Kiosk {
        GreeterComponent: GreetHello,
    }
}

check_components! {
    Kiosk {
        GreetHello,
    }
}

fn main() {}
