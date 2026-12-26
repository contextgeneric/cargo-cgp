//! Plain code outside any CGP macro names types of a module without their context: a struct in a
//! literal, a variant in an expression and in a pattern, and a struct that nothing else ties to a
//! context. The alias `Amount<Context>` is a projection of its context, so the compiler cannot
//! infer the context, also where the signature names it. Each `[CGP-E074]` must name the type. The
//! `help` must write the context that the signature gives, as `Amount::<App>`, and leave a gap for
//! it in `three`, whose signature gives none.
//!
//! CGP error class: module type parameter mismatch (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/module-type-parameters.md).

//@quality: acceptable
//@codes: CGP-E074

use cgp::prelude::*;

#[cgp_type]
pub trait HasQuantityType {
    type Quantity;
}

#[cgp_module(HasAmountTypes)]
#[use_type(HasQuantityType.Quantity)]
pub mod amount_types {
    use super::HasQuantityType;

    pub struct Amount {
        pub quantity: Quantity,
    }

    pub enum Balance {
        Held(Quantity),
        Empty,
    }
}

pub struct App;

delegate_components! {
    App {
        QuantityTypeProviderComponent: UseType<u64>,
    }
}

pub fn double(amount: &Amount<App>) -> Amount<App> {
    let doubled = Amount {
        quantity: amount.quantity * 2,
    };
    doubled
}

pub fn hold(quantity: u64) -> Balance<App> {
    let balance = Balance::Held(quantity);
    balance
}

pub fn is_held(balance: &Balance<App>) -> bool {
    if let Balance::Held(_) = balance {
        true
    } else {
        false
    }
}

pub fn three() -> u64 {
    let amount = Amount { quantity: 3u64 };
    amount.quantity
}

fn main() {}
