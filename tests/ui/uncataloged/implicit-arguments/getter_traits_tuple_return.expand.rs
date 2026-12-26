#![feature(prelude_import)]
//! Owned getters that return a tuple with a `String` in it.
//!
//! rustc's message for a tuple ends in "is not satisfied in `(String, u8)`". The tool names the
//! getter in a `[CGP-E071]`, whose help returns the tuple by reference. `HasPairAndName` also has
//! the owned `name`, and rustc's two errors on it become one `[CGP-E071]` that names both getters.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasPair {
    fn pair(&self) -> (String, u8);
}
impl<__Context__> HasPair for __Context__
where
    __Context__: HasField<Symbol!("pair"), Value = (String, u8)>,
{
    fn pair(&self) -> (String, u8) {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("pair")>),
        )
    }
}
pub trait HasPairAndName {
    fn pair(&self) -> (String, u8);
    fn name(&self) -> String;
}
impl<__Context__> HasPairAndName for __Context__
where
    __Context__: HasField<Symbol!("pair"), Value = (String, u8)>,
    __Context__: HasField<Symbol!("name"), Value = String>,
{
    fn pair(&self) -> (String, u8) {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("pair")>),
        )
    }
    fn name(&self) -> String {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("name")>),
        )
    }
}
fn main() {}
