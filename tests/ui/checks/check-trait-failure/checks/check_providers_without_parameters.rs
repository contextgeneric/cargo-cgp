//! A `#[check_providers]` entry that names no parameters, for a component that takes some.
//!
//! The check asserts `IsProviderFor` on `ShowText`, and not `CanUseComponent` on `App`, so it is no
//! `[CGP-E060]`. The tool reports the type that the provider serves.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E002 CGP-E102 CGP-E127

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

// MISTAKE: the entry names no parameters.
check_components! {
    #[check_providers(ShowText)]
    App {
        ShowerComponent,
    }
}

fn main() {}
