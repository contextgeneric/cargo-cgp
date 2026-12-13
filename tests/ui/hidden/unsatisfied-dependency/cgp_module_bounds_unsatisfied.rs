//! A `#[cgp_module]` type with `#[bounds(Clone)]` and `#[derive(Clone)]` over an abstract type that
//! the context sets to a type without `Clone`, and `main` calls the module's builder. The module's
//! impl requires `Wallet<Self>: Clone`, which the derive meets only for a `Clone` currency, so the
//! call fails with `E0599`. The fix is a `Clone` currency, or dropping the bound.
//!
//! CGP error class: unsatisfied dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: none

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
pub mod wallets {
    use super::HasCurrencyType;

    #[bounds(Clone)]
    #[derive(Clone)]
    pub struct Wallet {
        pub currency: Currency,
    }

    pub fn wallet(currency: Currency) -> Wallet {
        Wallet { currency }
    }
}

pub struct NotClone;

pub struct App;

delegate_components! {
    App {
        CurrencyTypeProviderComponent: UseType<NotClone>,
    }
}

fn main() {
    let _ = App::wallet(NotClone);
}
