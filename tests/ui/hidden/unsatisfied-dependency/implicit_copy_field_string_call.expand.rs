#![feature(prelude_import)]
//! A bare owned `#[implicit]` `String` argument, reached by a method call rather than a check.
//!
//! A bare owned implicit argument reads through `CopyField`, whose `ValueGetter` impl requires the
//! context's field type to be `Copy`. `App`'s `name` field is a `String`, so calling `greet` fails,
//! and the tool reports "the trait bound `String: Copy` is not satisfied" through `CopyField`'s
//! `ValueGetter`, without saying to borrow the argument as `&str` or to clone it with
//! `#[implicit(CloneField)]`.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
///The trait for the `greet` operation.
pub trait Greet {
    ///The `greet` operation.
    fn greet(&self) -> String;
}
impl<__Context__> Greet for __Context__
where
    CopyField: ValueGetter<Self, Symbol!("name"), Value = String>,
{
    fn greet(&self) -> String {
        let name: String = <CopyField as ValueGetter<
            Self,
            Symbol!("name"),
        >>::get_value(self, ::core::marker::PhantomData);
        ::alloc::__export::must_use({
            ::alloc::fmt::format(format_args!("Hello, {0}!", name))
        })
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
fn main() {
    let _ = App { name: "a".into() }.greet();
}
