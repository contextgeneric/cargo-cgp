#![feature(prelude_import)]
//! Getter traits whose owned returns hold a type parameter inside another type.
//!
//! A bound `Copy` on the parameters lets the macro copy `first`, `entry`, and `tag`, and no bound
//! lets it copy a `Vec`. rustc's errors stay, at the attribute, and name no getter.
//!
//! CGP error class: none yet; a getter trait's owned return outside the catalog.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasEntries<Key, Value> {
    fn first(&self) -> Option<Key>;
    fn entry(&self) -> (Key, [Value; 2]);
    fn tag(&self) -> (PhantomData<Key>, Value);
    fn all(&self) -> Vec<Value>;
}
impl<__Context__, Key, Value> HasEntries<Key, Value> for __Context__
where
    __Context__: HasField<Symbol!("first"), Value = Option<Key>>,
    __Context__: HasField<Symbol!("entry"), Value = (Key, [Value; 2])>,
    __Context__: HasField<Symbol!("tag"), Value = (PhantomData<Key>, Value)>,
    __Context__: HasField<Symbol!("all"), Value = Vec<Value>>,
{
    fn first(&self) -> Option<Key> {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("first")>),
        )
    }
    fn entry(&self) -> (Key, [Value; 2]) {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("entry")>),
        )
    }
    fn tag(&self) -> (PhantomData<Key>, Value) {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("tag")>),
        )
    }
    fn all(&self) -> Vec<Value> {
        copy_value(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("all")>),
        )
    }
}
fn main() {}
