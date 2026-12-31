//! The older form of a loop over registered types: a table for `UseDelegate`, whose keys are the
//! types themselves.
//!
//! `ShowTable` has an entry for each type in `DefaultImpls1<ShowerComponent>`, and none for `Item`.
//!
//! CGP error class: unregistered namespace path (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/unregistered-namespace-path.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E114

use cgp::core::component::DefaultImpls1;
use cgp::prelude::*;

#[cgp_component(Shower)]
#[derive_delegate(UseDelegate<T>)]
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

pub struct ShowTable;

delegate_components! {
    ShowTable {
        for <T, Provider> in DefaultImpls1<ShowerComponent> {
            T: Provider,
        }
    }
}

pub struct App;

delegate_components! {
    App {
        ShowerComponent: UseDelegate<ShowTable>,
    }
}

check_components! {
    App {
        ShowerComponent: [u8, Item],
    }
}

fn main() {}
