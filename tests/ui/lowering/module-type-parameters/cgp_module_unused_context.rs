//! A `#[cgp_module]` type that names neither an abstract type nor `Self`, in a module with
//! `#[generics(T)]`. Every capturing type's alias takes the context, so `Boxed<Context, T>` fails
//! with `E0091` on its unused `Context`. The fix is a `PhantomData<Self>` field.
//!
//! CGP error class: module type parameter mismatch (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/module-type-parameters.md).

//@quality: acceptable
//@codes: none

use cgp::prelude::*;

#[cgp_module]
#[generics(T)]
pub mod boxes {
    pub struct Boxed {
        pub item: T,
    }
}

fn main() {}
