//! A check entry that names a parameter its provider does not serve, where another one would pass.
//!
//! `ShowText` serves `String` alone, and the entry checks `u8`. The entry names its parameter, so
//! the mistake is no `[CGP-E060]`, and the tool reports the type that the provider serves.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E127

use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: &T) -> String;
}

#[cgp_impl(new ShowText)]
impl Shower<String> {
    fn show(&self, value: &String) -> String {
        value.clone()
    }
}

pub struct App;

delegate_components! {
    App {
        ShowerComponent: ShowText,
    }
}

// MISTAKE: the provider does not serve `u8`.
check_components! {
    App {
        ShowerComponent: u8,
    }
}

fn main() {}
