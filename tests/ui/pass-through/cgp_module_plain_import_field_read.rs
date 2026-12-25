//! A `#[cgp_fn]` imports a `#[cgp_module]` type with a plain `#[use_type]` import and reads one of
//! its fields. A plain import keeps the type opaque, an associated type of the module's trait, so
//! the field read fails with `E0609`, as it would on any associated type. The fix is the open
//! import, `Amounts.{open Amount}`, which pins the type to the module's struct.
//!
//! CGP error class: none; plain Rust the tool passes through.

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
#[use_type(Amounts.Amount)]
pub fn cents_of(&self, amount: &Amount) -> u64 {
    amount.cents
}

fn main() {}
