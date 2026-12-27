//! An open import of a module's generic associated type, written without the trait's argument, in
//! a module whose `#[generics]` parameter has a default. The alias of a type with parameters of its
//! own keeps no default, so the pin gives it too few arguments (`E0107`), and the misplaced
//! argument adds an `E0277`. The fix is to name the trait's argument, as
//! `Tags<u8>.{open Tagged<u32>}`.
//!
//! CGP error class: module type parameter mismatch (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/module-type-parameters.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_module]
#[generics(T = u8)]
#[use_type(HasCurrencyType.Currency)]
pub mod tags {
    use super::HasCurrencyType;

    pub struct Tagged<V> {
        pub currency: Currency,
        pub tag: T,
        pub value: V,
    }
}

#[cgp_fn]
#[use_type(Tags.{open Tagged<u32>})]
pub fn value_of(&self, tagged: Tagged<u32>) -> u32 {
    let Tagged { value, .. } = tagged;
    value
}

fn main() {}
