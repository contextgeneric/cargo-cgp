//! A `#[cgp_module]` type that names neither an abstract type nor `Self`, in a module with
//! `#[generics(T)]`. Every capturing type's alias takes the context, so `Boxed<Context, T>` fails
//! with `E0091` on its unused `Context`. The fix is a `PhantomData<Self>` field.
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
pub mod boxes {
    pub struct Boxed {
        pub item: T,
    }
}

fn main() {}
