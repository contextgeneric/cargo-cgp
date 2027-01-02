#![feature(prelude_import)]
//! A private `#[cgp_module]` type that names `Self`, in the signature of a private function without
//! `where Self: Sized`. The struct behind the type takes the context as a type parameter, which
//! must be sized, while the private trait's method does not assume `Self: Sized`, so the signature
//! fails with `E0277` on the attribute. Of rustc's two suggestions, the bound on the function is
//! the fix; the `?Sized` relaxation names a struct header the user cannot write.
//!
//! CGP error class: module type parameter mismatch (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/module-type-parameters.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
mod holders {
    use core::marker::PhantomData;
    #[doc(hidden)]
    pub mod holders_types {
        #[allow(unused_imports)]
        use super::*;
        pub(super) struct Holder<__Context__> {
            pub(super) context: PhantomData<__Context__>,
        }
    }
    #[allow(dead_code)]
    type Holder<Context> = holders_types::Holder<Context>;
    ///The trait for the `holders` module.
    pub trait Holders {}
    impl<__Context__> Holders for __Context__ {}
    ///The private functions of the `holders` module.
    trait __HoldersPrivate: Holders {
        ///The `take` operation.
        fn take(holder: Holder<Self>) -> u8;
    }
    impl<__Context__> __HoldersPrivate for __Context__ {
        fn take(holder: Holder<Self>) -> u8 {
            let _ = holder;
            1
        }
    }
}
pub use holders::*;
fn main() {}
