//! A `#[cgp_module]` with `#[generics(T)]` whose type leaves `T` unused. Every type of a generic
//! module takes every module generic, so the struct `Tag<Currency, T>` that the macro writes fails
//! with `E0392`.
//! The fix is a `PhantomData<T>` field, or a module of its own for the type.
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
#[generics(T)]
#[use_type(HasCurrencyType.Currency)]
pub mod tags {
    use super::HasCurrencyType;

    pub struct Tag {
        pub currency: Currency,
    }
}

fn main() {}
