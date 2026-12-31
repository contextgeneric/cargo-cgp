//! A provider's table that takes its entries from a loop over registered types, checked for a type
//! that nothing registers.
//!
//! `ShowDefaults` loops over the types that providers register with `#[default_impl]`, and
//! `ShowListed` over a namespace of the program. `ShowJoined` joins a namespace that holds the
//! loop. `Item` is registered in none of them, so each table lacks an entry for it. The program
//! never wrote a bound on `DefaultImpls1` or on `ListedTypes`, which the loops bring in.
//!
//! `AppWithLoop` has the loop in its own table, so there the context itself lacks the wiring.
//!
//! CGP error class: unregistered namespace path (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/unregistered-namespace-path.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E103 CGP-E113 CGP-E114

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

cgp_namespace! {
    new ListedTypes {
        u8: ShowU8,
    }
}

pub struct ShowListed;

delegate_components! {
    ShowListed {
        open ShowerComponent;

        for <T, Provider> in ListedTypes {
            @ShowerComponent.T: Provider,
        }
    }
}

cgp_namespace! {
    new ShowNamespace {
        open ShowerComponent;

        for <T, Provider> in DefaultImpls1<ShowerComponent> {
            @ShowerComponent.T: Provider,
        }
    }
}

pub struct ShowJoined;

delegate_components! {
    ShowJoined {
        namespace ShowNamespace;
    }
}

pub struct AppWithDefaults;

delegate_components! {
    AppWithDefaults {
        ShowerComponent: ShowDefaults,
    }
}

pub struct AppWithList;

delegate_components! {
    AppWithList {
        ShowerComponent: ShowListed,
    }
}

pub struct AppWithJoin;

delegate_components! {
    AppWithJoin {
        ShowerComponent: ShowJoined,
    }
}

pub struct AppWithLoop;

delegate_components! {
    AppWithLoop {
        open ShowerComponent;

        for <T, Provider> in DefaultImpls1<ShowerComponent> {
            @ShowerComponent.T: Provider,
        }
    }
}

check_components! {
    AppWithDefaults {
        ShowerComponent: [u8, Item],
    }
}

check_components! {
    AppWithList {
        ShowerComponent: [u8, Item],
    }
}

check_components! {
    AppWithJoin {
        ShowerComponent: [u8, Item],
    }
}

check_components! {
    AppWithLoop {
        ShowerComponent: [u8, Item],
    }
}

fn main() {}
