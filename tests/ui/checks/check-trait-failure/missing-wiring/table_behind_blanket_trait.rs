//! A table that a provider asks about through a blanket trait, which looks a key up in it.
//!
//! `HoldsNumbers` holds for every type with an entry for `u8`, and `Numbers` has none. The lookup
//! is on the type that `HoldsNumbers` is asked of, as the lookup of a wired provider is on that
//! provider. The tool therefore says that `Numbers` is no provider of `HoldsNumbers`, which is no
//! component, where an entry for `u8` is missing.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E104 CGP-E115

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
