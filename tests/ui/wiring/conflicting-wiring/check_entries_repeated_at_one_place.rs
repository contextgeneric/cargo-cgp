//! Several entries that are each listed twice, whose check impls share a place.
//!
//! Each error reads as the check that the compiler's message names. The table of `App` lists a list
//! of parameters twice, so four checks are repeated, and each is reported. One macro writes the
//! tables of `Shop` and `Mall`, whose contexts have a parameter. The message leaves it open, as
//! `Mall<_>`, and the tool finds the context by its name. Another macro writes the tables of
//! `east::Stall` and `west::Stall`, which share a name, so the message and the report give the
//! path.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).

//@quality: acceptable
//@codes: CGP-E015

use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: T) -> String;
}

#[cgp_impl(new ShowNothing)]
impl<T> Shower<T> {
    fn show(&self, _value: T) -> String {
        String::new()
    }
}

#[cgp_component(Pricer)]
pub trait CanPrice<T> {
    fn price(&self, value: T) -> u64;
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

// MISTAKE: the table lists each of the four checks twice.
check_components! {
    App {
        [ShowerComponent, PricerComponent]: [String, u8],
        [ShowerComponent, PricerComponent]: [String, u8],
    }
}

macro_rules! show_and_check {
    ($($context:ident),*) => {
        $(
            pub struct $context<T>(pub T);

            delegate_components! {
                <T> $context<T> {
                    ShowerComponent: ShowNothing,
                }
            }

            check_components! {
                <T> $context<T> {
                    ShowerComponent: u8,
                    ShowerComponent: u8,
                }
            }
        )*
    };
}

// MISTAKE: the macro lists `ShowerComponent: u8` twice in each table.
show_and_check!(Shop, Mall);

macro_rules! open_stalls {
    ($($side:ident),*) => {
        $(
            pub mod $side {
                use super::*;

                pub struct Stall;

                delegate_components! {
                    Stall {
                        ShowerComponent: ShowNothing,
                    }
                }

                check_components! {
                    Stall {
                        ShowerComponent: u8,
                        ShowerComponent: u8,
                    }
                }
            }
        )*
    };
}

// MISTAKE: the macro lists `ShowerComponent: u8` twice in each table.
open_stalls!(east, west);

fn main() {}
