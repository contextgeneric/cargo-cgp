//! A `#[cgp_fn]` builds a `#[cgp_module]` struct under a plain `#[use_type]` import. A plain import
//! keeps the type opaque, an associated type of the module's trait, so the struct literal is no
//! value of it, and rustc's `E0308` finds the hidden `__Amount`. `[CGP-E073]` must say that
//! `Amount` is not open there, and the `help` must open it, which pins the type to the module's
//! struct.
//!
//! CGP error class: module type parameter mismatch (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/module-type-parameters.md).

//@quality: acceptable
//@codes: CGP-E073

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
pub mod amounts {
    use super::HasCurrencyType;
    pub struct Amount {
        pub currency: Currency,
        pub cents: u64,
    }
}

#[cgp_fn]
#[use_type(Amounts.Amount, HasCurrencyType.Currency)]
pub fn zero(&self, currency: Currency) -> Amount {
    Amount { currency, cents: 0 }
}
fn main() {}
