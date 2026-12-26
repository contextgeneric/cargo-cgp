//! A table that a provider asks about through a blanket trait, which looks a key up in it.
//!
//! `HoldsNumbers` holds for every type with an entry for `u8`, and `Numbers` has none. The lookup
//! is on the type that `HoldsNumbers` is asked of, as the lookup of a wired provider is on that
//! provider. But `HoldsNumbers` is no component, so `Numbers` is a table that lacks an entry, and
//! no type that was wired as a provider.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E104 CGP-E114

use cgp::core::component::DelegateComponent;
use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

pub trait HoldsNumbers {}

impl<Table> HoldsNumbers for Table where Table: DelegateComponent<u8> {}

pub trait HasTable {
    type Table;
}

#[cgp_impl(new Greet)]
impl Greeter
where
    Self: HasTable<Table: HoldsNumbers>,
{
    fn greet(&self) {}
}

/// A table without an entry.
pub struct Numbers;

pub struct App;

impl HasTable for App {
    type Table = Numbers;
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
