//! Checks that the program writes by hand, without parameters for a component that takes one.
//!
//! The impls are one of the program's own check trait, one of the trait that a table generates, and
//! one by a macro of the program that has the name of CGP's. None is an entry of a table, so no
//! `[CGP-E060]` asks for parameters at an entry. The tool names the cause instead: the provider
//! implements the component for `String`, and the checks ask for `()`. The three share it, so one
//! report has them all.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E127

use cgp::core::component::CanUseComponent;
use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: &T);
}

#[cgp_impl(new ShowText)]
impl Shower<String> {
    fn show(&self, _value: &String) {}
}

pub struct App;

pub struct Mall;

pub struct Shop;

delegate_components! {
    App {
        ShowerComponent: ShowText,
    }
}

delegate_components! {
    Mall {
        ShowerComponent: ShowText,
    }
}

delegate_components! {
    Shop {
        ShowerComponent: ShowText,
    }
}

pub trait CheckShower: CanUseComponent<ShowerComponent> {}

// MISTAKE: the trait checks the component at the unit parameters.
impl CheckShower for App {}

check_components! {
    Mall {
        ShowerComponent: String,
    }
}

// MISTAKE: an impl of the table's check trait at the unit parameters.
impl __CheckMall<ShowerComponent, ()> for Mall {}

pub mod own {
    use cgp::core::component::CanUseComponent;

    use super::{Shop, ShowerComponent};

    // A macro of the program with the name of CGP's.
    macro_rules! check_components {
        ($context:ident) => {
            pub trait CheckByOwnMacro: CanUseComponent<ShowerComponent> {}

            impl CheckByOwnMacro for $context {}
        };
    }

    // MISTAKE: the macro's trait checks the component at the unit parameters.
    check_components!(Shop);
}

fn main() {}
