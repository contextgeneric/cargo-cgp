//! An open import of a `#[cgp_module]` type from a consumer that imports the module's trait but not
//! the type's alias. The open import pins the type to the alias at the trait's path,
//! `Amount<Self>`, so the generated bound and the rewritten pattern name `Amount`, which the
//! consumer's scope lacks (`E0425`, `E0422`). The fix is to import the alias beside the trait, as
//! `use ledger::{Amount, Amounts};`.
//!
//! CGP error class: out-of-scope generated name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/out-of-scope-generated-name.md).

//@quality: acceptable
//@codes: none

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

pub mod ledger {
    use cgp::prelude::*;

    use super::HasCurrencyType;

    #[cgp_module]
    #[use_type(HasCurrencyType.Currency)]
    pub mod amounts {
        use super::HasCurrencyType;

        pub struct Amount {
            pub currency: Currency,
            pub cents: u64,
        }
    }
}

use ledger::Amounts;

#[cgp_fn]
#[use_type(Amounts.{open Amount})]
pub fn cents_of(&self, amount: Amount) -> u64 {
    let Amount { cents, .. } = amount;
    cents
}

fn main() {}
