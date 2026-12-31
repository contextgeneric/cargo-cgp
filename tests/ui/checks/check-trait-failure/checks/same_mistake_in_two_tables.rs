//! The same mistake in two check tables, for each kind of mistake that a table can hold.
//!
//! Each table gets its own error, although the two read alike: a type that is no component's key
//! (`[CGP-E062]`), an entry without parameters (`[CGP-E060]`), and an entry that is listed twice
//! (`[CGP-E015]`). So do two contexts of one name. Inside one table, a wrong key gives an error for
//! each of its parameters, and a provider that is named three times gives two. One report is left
//! of each mistake there.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E015 CGP-E060 CGP-E062

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) -> String {
        "hello".to_owned()
    }
}

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: &T) -> String;
}

#[cgp_impl(new ShowByte)]
impl Shower<u8> {
    fn show(&self, value: &u8) -> String {
        value.to_string()
    }
}

pub struct NotAKey;

pub struct App;

delegate_components! {
    App {
        GreeterComponent: GreetHello,
        ShowerComponent: ShowByte,
    }
}

mod first {
    use super::*;

    pub struct Shop;

    delegate_components! {
        Shop {
            ShowerComponent: ShowByte,
        }
    }

    // MISTAKE: `NotAKey` is no component's key, and `ShowerComponent` takes a parameter.
    check_components! {
        App {
            NotAKey: [u8, u16],
            ShowerComponent,
        }

        Shop {
            ShowerComponent,
        }
    }

    // MISTAKE: the entry is listed twice.
    check_components! {
        #[check_trait(CheckRepeated)]
        App {
            GreeterComponent,
            GreeterComponent,
        }
    }
}

mod second {
    use super::*;

    pub struct Shop;

    delegate_components! {
        Shop {
            ShowerComponent: ShowByte,
        }
    }

    // MISTAKE: the same as in `first`.
    check_components! {
        App {
            NotAKey: [u8, u16],
            ShowerComponent,
        }

        Shop {
            ShowerComponent,
        }
    }

    // MISTAKE: the same as in `first`.
    check_components! {
        #[check_trait(CheckRepeated)]
        App {
            GreeterComponent,
            GreeterComponent,
        }
    }
}

// MISTAKE: the provider is named three times, which is one mistake.
check_components! {
    #[check_providers(GreetHello, GreetHello, GreetHello)]
    App {
        GreeterComponent,
    }
}

fn main() {}
