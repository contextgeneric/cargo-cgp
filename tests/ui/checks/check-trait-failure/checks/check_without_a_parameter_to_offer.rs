//! A check entry that names no parameters, for a provider that is generic over what it implements.
//!
//! `ShowList` serves `Vec<T>` for every `T`, so no single parameter can be offered. `[CGP-E060]`
//! declines, and the tool reports the check at the unit parameters as a provider that does not
//! serve `()`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E127

use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: &T) -> String;
}

#[cgp_impl(new ShowList)]
impl<T> Shower<Vec<T>> {
    fn show(&self, value: &Vec<T>) -> String {
        value.len().to_string()
    }
}

pub struct App;

delegate_components! {
    App {
        ShowerComponent: ShowList,
    }
}

// MISTAKE: the entry names no parameters.
check_components! {
    App {
        ShowerComponent,
    }
}

fn main() {}
