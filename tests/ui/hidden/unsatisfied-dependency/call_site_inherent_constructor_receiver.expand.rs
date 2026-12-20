#![feature(prelude_import)]
//! A `#[cgp_fn]` method called on the result of an inherent constructor, on a context that lacks
//! the field it reads.
//!
//! `main` calls `App::new().next_port()`. The call-site anchor types `App::new()` through
//! `App`'s inherent impl, as its declared output `App`. `next_port` reads
//! `#[implicit] port: u16`, which `App` lacks. The block leads with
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
impl App {
    pub fn new() -> Self {
        App { title: "main".to_owned() }
    }
}
fn main() {
    let _ = App::new().next_port();
}
