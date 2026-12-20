#![feature(prelude_import)]
//! Two traits in scope with a method of one name and different outputs, one of whose results
//! reaches a CGP call.
//!
//! `MakeApp::make` returns `App` and `MakeGuest::make` returns `Guest`, and both traits are in
//! scope. `AppFactory.make().next_port()` calls `next_port`, whose `#[implicit] port: u16` needs a
//! `port` field. `App` lacks that field. The call-site anchor does not type a method call's result,
//! so the receiver stays untyped. rustc's `E0599` stays, and its note names the unmet
//! `App: HasField<Symbol!("port")>` among the bounds. A typer that guessed `make`'s output by its
//! name alone could take `Guest`. `Guest` has the field.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
///The trait for the `next_port` operation.
pub trait NextPort {
    ///The `next_port` operation.
    fn next_port(&self) -> u16;
}
impl<__Context__> NextPort for __Context__
where
    CopyField: ValueGetter<Self, Symbol!("port"), Value = u16>,
{
    fn next_port(&self) -> u16 {
        let port: u16 = <CopyField as ValueGetter<
            Self,
            Symbol!("port"),
        >>::get_value(self, ::core::marker::PhantomData);
        port + 1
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
    pub port: u16,
}
impl HasField<Symbol!("port")> for Guest {
    type Value = u16;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("port")>,
    ) -> &Self::Value {
        &self.port
    }
}
impl HasFieldMut<Symbol!("port")> for Guest {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("port")>,
    ) -> &mut Self::Value {
        &mut self.port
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
        Guest { port: 8080 }
    }
}
fn main() {
    let _ = AppFactory.make().next_port();
    let _ = GuestFactory.make().next_port();
}
