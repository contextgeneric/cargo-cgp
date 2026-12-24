//! A provider that looks a key up in a table which its context names by an associated type.
//!
//! `Greet` needs an entry of the context's `Table` for `u8`, and `Greetings` has none. The table is
//! neither the context nor part of the provider's type, so the tool takes it for a type that is
//! wired as a provider. `[CGP-E115]` then says that `Greetings` is no provider of `Greeter`, where
//! an entry for `u8` is missing. The `help` is wrong too: `Greet` provides `Farewell`, and not
//! `Greetings`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E115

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
