//! A private `#[cgp_module]` type that names `Self`, in the signature of a private function without
//! `where Self: Sized`. The struct behind the type takes the context as a type parameter, which
//! must be sized, while the private trait's method does not assume `Self: Sized`, so the signature
//! fails with `E0277` on the attribute. Of rustc's two suggestions, the bound on the function is
//! the fix; the `?Sized` relaxation names a struct header the user cannot write.
//!
//! CGP error class: module type parameter mismatch (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/module-type-parameters.md).

//@quality: acceptable
//@codes: none

use cgp::prelude::*;

#[cgp_module]
pub mod holders {
    use core::marker::PhantomData;

    struct Holder {
        context: PhantomData<Self>,
    }

    fn take(holder: Holder) -> u8 {
        let _ = holder;
        1
    }
}

fn main() {}
