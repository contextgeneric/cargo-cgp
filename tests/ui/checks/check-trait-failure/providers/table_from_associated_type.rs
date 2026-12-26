//! A provider that looks a key up in a table which its context names by an associated type.
//!
//! `Greet` needs an entry of the context's `Table` for `u8`, and `Greetings` has none. The table is
//! neither the context nor part of the provider's type, and without an entry nothing on it shows
//! that it is a table. The bound of `Greet` does, since it looks the key up in another type than
//! `Greet`. The `[CGP-E114]` names the missing entry and the table, and the `help` adds the entry.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E114

use cgp::core::component::DelegateComponent;
use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_component(Farewell)]
pub trait CanFarewell {
    fn farewell(&self);
}

pub trait HasGreetings {
    type Table;
}

/// Provides both components, and looks the entry for `u8` up in the context's table.
#[cgp_impl(new Greet)]
impl Greeter
where
    Self: HasGreetings<Table: DelegateComponent<u8>>,
{
    fn greet(&self) {}
}

#[cgp_impl(Greet)]
impl Farewell {
    fn farewell(&self) {}
}

/// A table without an entry.
pub struct Greetings;

pub struct App;

impl HasGreetings for App {
    type Table = Greetings;
}

delegate_components! {
    App {
        GreeterComponent: Greet,
    }
}

check_components! {
    App {
        GreeterComponent,
    }
}

fn main() {}
