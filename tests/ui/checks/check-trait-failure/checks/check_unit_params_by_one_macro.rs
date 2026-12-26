//! Checks without parameters in several tables that one macro of the program writes.
//!
//! Every table's entry has the place of the key in the macro, and the tool reads the first check
//! there. For `App` and `Shop`, both of which fail, the `[CGP-E060]` names `App` alone, and the
//! error on `Shop` is dropped as a repeat. For `Mall` and `Stall`, it blames `Mall`, whose check
//! passes, and never names `Stall`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: usability
//@codes: CGP-E060

use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: &T);
}

#[cgp_impl(new ShowByte)]
impl Shower<u8> {
    fn show(&self, _value: &u8) {}
}

#[cgp_impl(new ShowText)]
impl Shower<String> {
    fn show(&self, _value: &String) {}
}

#[cgp_impl(new ShowAny)]
impl<T> Shower<T> {
    fn show(&self, _value: &T) {}
}

macro_rules! show_both {
    ($($context:ident: $provider:ident),*) => {
        $(
            pub struct $context;

            delegate_components! {
                $context {
                    ShowerComponent: $provider,
                }
            }

            check_components! {
                $context {
                    ShowerComponent,
                }
            }
        )*
    };
}

// MISTAKE: the macro names no parameters for either context.
show_both!(App: ShowByte, Shop: ShowText);

macro_rules! show_generic {
    ($($context:ident<T>: $provider:ident),*) => {
        $(
            pub struct $context<T>(pub T);

            delegate_components! {
                <T> $context<T> {
                    ShowerComponent: $provider,
                }
            }

            check_components! {
                <T> $context<T> {
                    ShowerComponent,
                }
            }
        )*
    };
}

// MISTAKE: `ShowAny` serves `()` too, but `ShowByte` does not.
show_generic!(Mall<T>: ShowAny, Stall<T>: ShowByte);

fn main() {}
