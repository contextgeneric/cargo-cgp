#![feature(prelude_import)]
//! An impl on a struct without wiring, whose supertrait is a `#[cgp_fn]` trait with two causes.
//!
//! `CanScale` needs `Area` of `Rectangle`, which lacks the field `width` and the trait `Plain`. The
//! headline names `Rectangle` plainly, since it wires nothing, as the headline of a call of `area`
//! does.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait Plain {}
///The trait for the `area` operation.
pub trait Area {
    ///The `area` operation.
    fn area(&self) -> f64;
}
impl<__Context__> Area for __Context__
where
    Self: Plain,
    CopyField: ValueGetter<Self, Symbol!("width"), Value = f64>,
{
    fn area(&self) -> f64 {
        let width: f64 = <CopyField as ValueGetter<
            Self,
            Symbol!("width"),
        >>::get_value(self, ::core::marker::PhantomData);
        width * width
    }
}
pub struct Rectangle {
    pub name: String,
}
impl HasField<Symbol!("name")> for Rectangle {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &Self::Value {
        &self.name
    }
}
impl HasFieldMut<Symbol!("name")> for Rectangle {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &mut Self::Value {
        &mut self.name
    }
}
pub trait CanScale: Area {}
impl CanScale for Rectangle {}
fn main() {}
