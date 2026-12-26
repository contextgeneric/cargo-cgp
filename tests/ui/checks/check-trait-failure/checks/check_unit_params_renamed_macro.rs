//! A check without parameters for a component that takes one, under a check macro that is imported
//! under another name.
//!
//! The `[CGP-E060]` names the entry of each table, and the help for `check_components!` fits. The
//! renamed `delegate_and_check_components!` gets the same form of help, `ShowerComponent: u8`,
//! which its entry cannot take. Under its own name, the help writes `#[check_params(u8)]`, as in
//! `generic_component_unit_params`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: usability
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
