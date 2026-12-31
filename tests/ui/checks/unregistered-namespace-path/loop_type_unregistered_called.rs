//! A call for a type that no provider registers, on a context whose provider takes its entries from
//! a loop over the registered types.
//!
//! The table of `ShowDefaults` has an entry for each type in `DefaultImpls1<ShowerComponent>`, and
//! none for `Item`. A program that only calls the component reaches the same gap as a check does.
//!
//! CGP error class: unregistered namespace path (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/unregistered-namespace-path.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E103 CGP-E114

use cgp::core::component::DefaultImpls1;
use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: &T) -> u8;
}

#[cgp_impl(new ShowU8)]
#[default_impl(u8 in DefaultImpls1<ShowerComponent>)]
impl Shower<u8> {
    fn show(&self, value: &u8) -> u8 {
        *value
    }
}

pub struct Item;

pub struct ShowDefaults;

delegate_components! {
    ShowDefaults {
        open ShowerComponent;

        for <T, Provider> in DefaultImpls1<ShowerComponent> {
            @ShowerComponent.T: Provider,
        }
    }
}

pub struct App;

delegate_components! {
    App {
        ShowerComponent: ShowDefaults,
    }
}

fn main() {
    App.show(&Item);
}
