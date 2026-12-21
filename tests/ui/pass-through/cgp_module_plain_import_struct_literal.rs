//! A `#[cgp_fn]` builds a `#[cgp_module]` struct under a plain `#[use_type]` import. A plain import
//! keeps the type opaque, an associated type of the module's trait. The struct literal
//! `Amount { currency, cents: 0 }` therefore fails with `E0308`, "expected associated type, found
//! `__Amount<_>`". The fix is the open import, `Amounts.{open Amount}`, which pins the type to the
//! module's struct.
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
#[use_type(Amounts.Amount, HasCurrencyType.Currency)]
pub fn zero(&self, currency: Currency) -> Amount {
    Amount { currency, cents: 0 }
}
fn main() {}
