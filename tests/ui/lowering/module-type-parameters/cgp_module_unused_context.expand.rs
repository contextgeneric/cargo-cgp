#![feature(prelude_import)]
//! A `#[cgp_module]` type that names neither an abstract type nor `Self`, in a module with
//! `#[generics(T)]`. Every capturing type's alias takes the context, so `Boxed<Context, T>` fails
//! with `E0091` on its unused `Context`. The fix is a `PhantomData<Self>` field.
//!
//! CGP error class: module type parameter mismatch (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/module-type-parameters.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
mod boxes {
    #[doc(hidden)]
    pub mod boxes_types {
        #[allow(unused_imports)]
        use super::*;
        pub struct Boxed<T> {
            pub item: T,
        }
    }
    pub type Boxed<Context, T> = boxes_types::Boxed<T>;
    ///The trait for the `boxes` module.
    pub trait Boxes<T> {
        ///The `Boxed` type.
        type Boxed;
    }
    impl<__Context__, T> Boxes<T> for __Context__ {
        ///The `Boxed` type.
        type Boxed = Boxed<Self, T>;
    }
}
pub use boxes::*;
fn main() {}
