#![feature(prelude_import)]
//! Calls that change fields which the context lacks.
//!
//! `App` lacks the fields `count` and `total`. A `#[cgp_fn]` changes each one, `add_both` uses both
//! functions, and a getter lends `count` by `&mut`. The call `read_count` reads the same missing
//! field. One message names both fields, with the way from each function to its field.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
///The trait for the `read_count` operation.
pub trait ReadCount {
    ///The `read_count` operation.
    fn read_count(&self) -> u32;
}
impl<__Context__> ReadCount for __Context__
where
    Self: HasField<Symbol!("count"), Value = u32>,
{
    fn read_count(&self) -> u32 {
        let count: &u32 = HasField::get_field(
            self,
            ::core::marker::PhantomData::<Symbol!("count")>,
        );
        *count
    }
}
///The trait for the `add_count` operation.
pub trait AddCount {
    ///The `add_count` operation.
    fn add_count(&mut self);
}
impl<__Context__> AddCount for __Context__
where
    Self: HasFieldMut<Symbol!("count"), Value = u32>,
{
    fn add_count(&mut self) {
        let count: &mut u32 = HasFieldMut::get_field_mut(
            self,
            ::core::marker::PhantomData::<Symbol!("count")>,
        );
        *count += 1;
    }
}
///The trait for the `add_total` operation.
pub trait AddTotal {
    ///The `add_total` operation.
    fn add_total(&mut self);
}
impl<__Context__> AddTotal for __Context__
where
    Self: HasFieldMut<Symbol!("total"), Value = u64>,
{
    fn add_total(&mut self) {
        let total: &mut u64 = HasFieldMut::get_field_mut(
            self,
            ::core::marker::PhantomData::<Symbol!("total")>,
        );
        *total += 1;
    }
}
///The trait for the `add_both` operation.
pub trait AddBoth {
    ///The `add_both` operation.
    fn add_both(&mut self);
}
impl<__Context__> AddBoth for __Context__
where
    Self: AddCount + AddTotal,
{
    fn add_both(&mut self) {
        self.add_count();
        self.add_total();
    }
}
pub trait HasCountMut {
    fn count(&mut self) -> &mut u32;
}
impl<__Context__> HasCountMut for __Context__
where
    __Context__: HasFieldMut<Symbol!("count"), Value = u32>,
{
    fn count(&mut self) -> &mut u32 {
        HasFieldMut::get_field_mut(self, ::core::marker::PhantomData::<Symbol!("count")>)
    }
}
///The trait for the `reset_count` operation.
pub trait ResetCount {
    ///The `reset_count` operation.
    fn reset_count(&mut self);
}
impl<__Context__> ResetCount for __Context__
where
    Self: HasCountMut,
{
    fn reset_count(&mut self) {
        *self.count() = 0;
    }
}
pub struct App {
    pub name: String,
}
impl HasField<Symbol!("name")> for App {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &Self::Value {
        &self.name
    }
}
impl HasFieldMut<Symbol!("name")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &mut Self::Value {
        &mut self.name
    }
}
pub fn run(app: &mut App) {
    app.read_count();
    app.add_count();
    app.add_total();
    app.add_both();
    app.reset_count();
}
fn main() {}
