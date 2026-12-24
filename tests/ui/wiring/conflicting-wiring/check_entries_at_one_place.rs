//! An entry listed twice whose check impl shares its place with the impls of other entries.
//!
//! The tool reads the entry off the first check impl at the caret. The table of `App` lists
//! `ShowerComponent: u8` twice, once in a list that also gives it `String`, and both impls of the
//! list stand on its first key. The `[CGP-E015]` names `ShowerComponent: String`, which is there
//! once. One macro of the program's own writes the tables of `Shop` and `Mall`, so their second
//! impls share a place. Both errors read as `Shop`'s, and one is dropped as a repeat of the other.
//! The one that stays names `Shop` in its message and `Mall` at its caret.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E015

use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: T) -> String;
}

#[cgp_component(Pricer)]
pub trait CanPrice<T> {
    fn price(&self, value: T) -> u64;
}

#[cgp_impl(new ShowNothing)]
impl<T> Shower<T> {
    fn show(&self, _value: T) -> String {
        String::new()
    }
}

#[cgp_impl(new PriceNothing)]
impl<T> Pricer<T> {
    fn price(&self, _value: T) -> u64 {
        0
    }
}

pub struct App;

delegate_components! {
    App {
        ShowerComponent: ShowNothing,
        PricerComponent: PriceNothing,
    }
}

// MISTAKE: the table lists `ShowerComponent: u8` twice.
check_components! {
    App {
        ShowerComponent: u8,
        [ShowerComponent, PricerComponent]: [String, u8],
    }
}

macro_rules! show_and_check {
    ($($context:ident),*) => {
        $(
            pub struct $context;

            delegate_components! {
                $context {
                    ShowerComponent: ShowNothing,
                }
            }

            check_components! {
                $context {
                    ShowerComponent: u8,
                    ShowerComponent: u8,
                }
            }
        )*
    };
}

// MISTAKE: the macro lists `ShowerComponent: u8` twice in each table.
show_and_check!(Shop, Mall);

fn main() {}
