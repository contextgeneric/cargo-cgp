//! Check traits that two tables name by hand after the names that the check macros derive.
//!
//! In `prefix_alone`, both tables name their check trait `__Check`, the prefix of a derived name
//! without a context. In `two_macros`, a `check_components!` table names its check trait
//! `__CanUseShop`, which the `delegate_and_check_components!` table derives for `Shop`. Neither
//! name says that two tables of one macro check one context, so each `[CGP-E016]` names the check
//! trait.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).

//@quality: acceptable
//@codes: CGP-E016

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

pub struct App;

delegate_components! {
    App {
        GreeterComponent: GreetHello,
    }
}

pub mod prefix_alone {
    use super::*;

    check_components! {
        #[check_trait(__Check)]
        App {
            GreeterComponent,
        }
    }

    // MISTAKE: the second table gives its check trait the same name.
    check_components! {
        #[check_trait(__Check)]
        App {
            GreeterComponent,
        }
    }
}

pub mod two_macros {
    use super::*;

    pub struct Shop;

    check_components! {
        #[check_trait(__CanUseShop)]
        App {
            GreeterComponent,
        }
    }

    // MISTAKE: this table derives the name that the first one gives.
    delegate_and_check_components! {
        Shop {
            GreeterComponent: GreetHello,
        }
    }
}

fn main() {}
