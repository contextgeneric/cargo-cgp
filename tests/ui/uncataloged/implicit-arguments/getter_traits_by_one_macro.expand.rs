#![feature(prelude_import)]
//! Two getter traits that one call of the program's macro writes.
//!
//! The tool finds the getters of an error by the outermost macro call. Both traits come from one
//! call, so each `[CGP-E071]` names the getters of both. `HasName` and `HasNick` both declare
//! `name`, which is listed once with the first one's type, so no help mentions the `Vec<u8>`.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
macro_rules! getters {
    ($first:ident, $second:ident) => {
        #[cgp_auto_getter] pub trait $first { fn name(& self) -> String; }
        #[cgp_auto_getter] pub trait $second { fn name(& self) -> Vec < u8 >; fn nick(&
        self) -> String; }
    };
}
pub trait HasName {
    fn name(&self) -> String;
}
impl<__Context__> HasName for __Context__
where
    __Context__: HasField<Symbol!("name"), Value = String>,
{
    fn name(&self) -> String {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("name")>),
        )
    }
}
pub trait HasNick {
    fn name(&self) -> Vec<u8>;
    fn nick(&self) -> String;
}
impl<__Context__> HasNick for __Context__
where
    __Context__: HasField<Symbol!("name"), Value = Vec<u8>>,
    __Context__: HasField<Symbol!("nick"), Value = String>,
{
    fn name(&self) -> Vec<u8> {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("name")>),
        )
    }
    fn nick(&self) -> String {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("nick")>),
        )
    }
}
fn main() {}
