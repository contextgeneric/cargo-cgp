#![feature(prelude_import)]
//! Two traits in scope with a method of one name and different outputs, one of whose results
//! reaches a CGP call.
//!
//! `MakeApp::make` returns `App` and `MakeGuest::make` returns `Guest`, and both traits are in
//! scope. `AppFactory.make().greet()` calls `greet`, whose `#[implicit] name: &str` needs a `name`
//! field that `App` lacks. rustc reports `E0599`, "no method named `greet` found for struct `App`",
//! and names no field. The tool keeps rustc's output, so the missing `name` is absent from it. A
//! typer that guessed `make`'s output by its name alone could take `Guest`, which has the field.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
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
            ::alloc::fmt::format(format_args!("Hello, {0}!", name))
        })
    }
}
pub struct App {
    pub title: String,
}
impl HasField<Symbol!("title")> for App {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("title")>,
    ) -> &Self::Value {
        &self.title
    }
}
impl HasFieldMut<Symbol!("title")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("title")>,
    ) -> &mut Self::Value {
        &mut self.title
    }
}
pub struct Guest {
    pub name: String,
}
impl HasField<Symbol!("name")> for Guest {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &Self::Value {
        &self.name
    }
}
impl HasFieldMut<Symbol!("name")> for Guest {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &mut Self::Value {
        &mut self.name
    }
}
pub trait MakeApp {
    fn make(&self) -> App;
}
pub trait MakeGuest {
    fn make(&self) -> Guest;
}
pub struct AppFactory;
pub struct GuestFactory;
impl MakeApp for AppFactory {
    fn make(&self) -> App {
        App { title: "main".to_owned() }
    }
}
impl MakeGuest for GuestFactory {
    fn make(&self) -> Guest {
        Guest { name: "Ada".to_owned() }
    }
}
fn main() {
    let _ = AppFactory.make().greet();
    let _ = GuestFactory.make().greet();
}
