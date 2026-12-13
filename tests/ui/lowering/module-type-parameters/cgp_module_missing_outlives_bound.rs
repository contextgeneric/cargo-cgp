//! A `#[cgp_module]` type that borrows an abstract type for the module's lifetime, `&'a Currency`,
//! without the outlives bound the impl's associated type needs, so the generated impl fails with
//! `E0309`. The fix is the bound on the module, as `#[uses(HasCurrencyType<Currency: 'a>)]` or
//! `#[extend_where(Currency: 'a)]`.
//!
//! CGP error class: module type parameter mismatch (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/module-type-parameters.md).

//@quality: acceptable
//@codes: none

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_module]
#[generics('a)]
#[use_type(HasCurrencyType.Currency)]
pub mod views {
    use super::HasCurrencyType;

    pub struct View {
        pub currency: &'a Currency,
    }
}

fn main() {}
