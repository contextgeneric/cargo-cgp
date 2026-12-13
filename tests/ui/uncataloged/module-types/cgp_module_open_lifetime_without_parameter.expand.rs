#![feature(prelude_import)]
//! An open import with a lifetime argument of a hand-written trait's associated type whose alias
//! takes no lifetime. The open import passes the lifetime to the associated type and the alias, so
//! both reject it (`E0107`). The fix is to drop the lifetime, or give the type and its alias one.
//!
//! CGP error class: none yet; a mistake in a `#[cgp_module]` type or an open import, outside the
//! catalog.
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
