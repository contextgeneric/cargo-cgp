//! A `#[cgp_module]` with `#[generics('a)]` whose type does not use `'a`. Every type takes the
//! module's lifetimes, so the struct that the macro writes fails with `E0392` on `'a`. The
//! fix is a `PhantomData<&'a ()>` field.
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

    pub struct Marker {
        pub currency: Currency,
    }
}

fn main() {}
