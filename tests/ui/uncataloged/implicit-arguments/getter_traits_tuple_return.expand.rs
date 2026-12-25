#![feature(prelude_import)]
//! Owned getters that return a tuple with a `String` in it.
//!
//! rustc's message for a tuple ends in "is not satisfied in `(String, u8)`", which the tool does
//! not take for a getter's error. So `HasPair` keeps rustc's error. Beside the owned `name` of
//! `HasPairAndName`, the `[CGP-E071]` names both getters, and rustc's error on the tuple stays too.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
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
