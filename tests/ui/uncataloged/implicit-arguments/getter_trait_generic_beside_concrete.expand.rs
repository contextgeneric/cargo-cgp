#![feature(prelude_import)]
//! A getter trait with a generic owned return beside an owned `String`.
//!
//! Both returns need `Copy`, and rustc reports each one at the attribute. The tool words both
//! errors as one `[CGP-E071]` on both getters. Its help for `key` offers the bound `Key: Copy`
//! beside a reference, and its help for `label` a reference alone.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasEntry<Key> {
    fn key(&self) -> Key;
    fn label(&self) -> String;
}
impl<__Context__, Key> HasEntry<Key> for __Context__
where
    __Context__: HasField<Symbol!("key"), Value = Key>,
    __Context__: HasField<Symbol!("label"), Value = String>,
{
    fn key(&self) -> Key {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("key")>),
        )
    }
    fn label(&self) -> String {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("label")>),
        )
    }
}
fn main() {}
