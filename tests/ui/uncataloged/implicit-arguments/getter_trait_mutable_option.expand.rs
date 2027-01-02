#![feature(prelude_import)]
//! Owned getters that take `&mut self`.
//!
//! The help of the `[CGP-E071]` writes each one with `&mut self`. The macro then lends the value of
//! an `Option` as `&mut`, so `nickname` returns `Option<&mut str>`, and an `Option<&str>` does not
//! compile.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasNicknames {
    fn name(&mut self) -> String;
    fn nickname(&mut self) -> Option<String>;
}
impl<__Context__> HasNicknames for __Context__
where
    __Context__: HasFieldMut<Symbol!("name"), Value = String>,
    __Context__: HasFieldMut<Symbol!("nickname"), Value = Option<String>>,
{
    fn name(&mut self) -> String {
        copy_value(
            HasFieldMut::get_field_mut(
                self,
                ::core::marker::PhantomData::<Symbol!("name")>,
            ),
        )
    }
    fn nickname(&mut self) -> Option<String> {
        copy_value(
            HasFieldMut::get_field_mut(
                self,
                ::core::marker::PhantomData::<Symbol!("nickname")>,
            ),
        )
    }
}
fn main() {}
