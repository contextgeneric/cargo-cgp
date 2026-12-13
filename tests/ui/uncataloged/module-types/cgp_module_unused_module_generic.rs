//! A `#[cgp_module]` with `#[generics(T)]` whose type leaves `T` unused. Every type of a generic
//! module takes every module generic, so the hidden item `__Tag<Currency, T>` fails with `E0392`.
//! The fix is a `PhantomData<T>` field, or a module of its own for the type.
//!
//! CGP error class: none yet; a mistake in a `#[cgp_module]` type or an open import, outside the
//! catalog.

//@quality: acceptable
//@codes: none

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_module]
#[generics(T)]
#[use_type(HasCurrencyType.Currency)]
pub mod tags {
    use super::HasCurrencyType;

    pub struct Tag {
        pub currency: Currency,
    }
}

fn main() {}
