#![feature(prelude_import)]
//! A call to a `#[cgp_fn]` whose bare owned `#[implicit]` argument copies a `String` field of
//! another argument.
//!
//! `name` is read from `request`, so the bound is on the type parameter `Request` of the generated
//! trait, and not on the context `App`. The call fails for `LoginRequest`, whose `name` is a
//! `String`. The help keeps the `in` of the attribute, since `App` has no such field.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
///The trait for the `user_name` operation.
pub trait UserName<Request> {
    ///The `user_name` operation.
    fn user_name(&self, request: &Request) -> String;
}
impl<__Context__, Request> UserName<Request> for __Context__
where
    CopyField: ValueGetter<Request, Symbol!("name"), Value = String>,
{
    fn user_name(&self, request: &Request) -> String {
        let name: String = <CopyField as ValueGetter<
            Request,
            Symbol!("name"),
        >>::get_value(request, ::core::marker::PhantomData);
        name
    }
}
pub struct LoginRequest {
    pub name: String,
}
impl HasField<Symbol!("name")> for LoginRequest {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &Self::Value {
        &self.name
    }
}
impl HasFieldMut<Symbol!("name")> for LoginRequest {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("name")>,
    ) -> &mut Self::Value {
        &mut self.name
    }
}
pub struct App;
fn main() {
    let request = LoginRequest {
        name: "alice".to_owned(),
    };
    {
        ::std::io::_print(format_args!("{0}\n", App.user_name(& request)));
    };
}
