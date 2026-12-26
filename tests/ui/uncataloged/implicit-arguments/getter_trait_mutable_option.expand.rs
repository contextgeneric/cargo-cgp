#![feature(prelude_import)]
//! Owned getters that take `&mut self`.
//!
//! The help writes each one with `&self`. With the `&mut self` of the trait, `Option<&str>` does
//! not compile, since the macro borrows an `Option` as the receiver is borrowed.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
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
