#![feature(prelude_import)]
//! A `#[cgp_fn]` method called on a dereferenced reference to a context that lacks the field it
//! reads.
//!
//! `app` is bound by `let` to `&App { … }`, and `main` calls `(*app).next_port()`. The call-site
//! anchor reads the receiver through the dereference, the binding's initializer, and the reference
//! to the struct literal, so it types the receiver as `App`. `next_port` reads
//! `#[implicit] port: u16`, which `App` lacks. The tool leads with
//! ``[CGP-E003] missing field `port` on `App` ``.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).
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
fn main() {
    let app = &App { title: "main".to_owned() };
    let _ = (*app).next_port();
}
