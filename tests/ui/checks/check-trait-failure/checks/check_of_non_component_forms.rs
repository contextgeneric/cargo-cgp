//! Check entries for types that are no component's key, in the forms that a table can write.
//!
//! `App` checks `NotAKey` at two parameters, and `Shop` its own type parameter, under a macro that
//! is imported by another name. `Mall` wires and checks `NotAKey` in one table. `Kiosk` checks the
//! provider `GreetHello` in place of the key that it is wired under. The tool reports each entry
//! once, by the type that stands in the place of the key.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E062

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
