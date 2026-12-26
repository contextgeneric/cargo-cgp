#![feature(prelude_import)]
//! A tuple-struct context reached through an implicit argument that reads a named field.
//!
//! `greet` reads the field `name`, which `Person` lacks. The compiler says that no method is found,
//! and the tool keeps that error, which names neither the field nor the trait's bound. The fix is
//! to give `Person` named fields, since a tuple struct cannot gain one.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/hidden-root-cause.md.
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
    Self: HasField<Symbol!("name"), Value: ::core::convert::AsRef<str> + 'static>,
{
    fn greet(&self) -> String {
        let name: &str = ::core::convert::AsRef::as_ref(
            HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("name")>),
        );
        ::alloc::__export::must_use({
            ::alloc::fmt::format(format_args!("Hello, {0}", name))
        })
    }
}
pub struct Person(pub String);
impl HasField<Index<0>> for Person {
    type Value = String;
    fn get_field(&self, key: ::core::marker::PhantomData<Index<0>>) -> &Self::Value {
        &self.0
    }
}
impl HasFieldMut<Index<0>> for Person {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Index<0>>,
    ) -> &mut Self::Value {
        &mut self.0
    }
}
fn main() {
    let _ = Person(String::new()).greet();
}
