#![feature(prelude_import)]
//! An open import that gives a lifetime argument to a hand-written trait's associated type, whose
//! type and alias take none. The open import passes the lifetime to both, so both reject it
//! (`E0107`). The fix is to drop the lifetime, or give the type and its alias one.
//!
//! CGP error class: module type parameter mismatch (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/module-type-parameters.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasView {
    type View;
}
pub struct ViewOf<Context>(pub core::marker::PhantomData<Context>);
pub type View<Context> = ViewOf<Context>;
///The trait for the `make_view` operation.
pub trait MakeView: HasView {
    ///The `make_view` operation.
    fn make_view(&self);
}
impl<__Context__> MakeView for __Context__
where
    Self: HasView<View<'static> = View<'static, Self>>,
{
    fn make_view(&self) {
        let _ = View::<'static, Self> {
            0: core::marker::PhantomData,
        };
    }
}
fn main() {}
