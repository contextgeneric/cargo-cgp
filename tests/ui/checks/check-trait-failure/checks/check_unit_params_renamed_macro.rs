//! A check without parameters for a component that takes one, under a check macro that is imported
//! under another name.
//!
//! The `[CGP-E060]` names the entry of each table, and its help has the form that the macro takes:
//! `ShowerComponent: u8` for the renamed `check_components!`, and `#[check_params(u8)]` for the
//! renamed `delegate_and_check_components!`. The macros' own names give the same helps, as in
//! `generic_component_unit_params`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E060

use cgp::prelude::{
    check_components as confirm, delegate_and_check_components as wire_and_confirm, *,
};

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: &T);
}

#[cgp_impl(new ShowByte)]
impl Shower<u8> {
    fn show(&self, _value: &u8) {}
}

pub struct App;

delegate_components! {
    App {
        ShowerComponent: ShowByte,
    }
}

// MISTAKE: the entry names no parameters.
confirm! {
    App {
        ShowerComponent,
    }
}

pub struct Shop;

// MISTAKE: the entry has no `#[check_params(...)]`.
wire_and_confirm! {
    Shop {
        ShowerComponent: ShowByte,
    }
}

fn main() {}
