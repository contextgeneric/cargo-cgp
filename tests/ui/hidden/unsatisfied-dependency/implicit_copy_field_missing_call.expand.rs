#![feature(prelude_import)]
//! A bare owned `#[implicit]` argument of a `Copy` type whose field the context lacks, reached by a
//! method call.
//!
//! `next_port` reads `#[implicit] port: u16`, which copies the field through `CopyField`'s
//! `ValueGetter`. `App` has no `port` field, and `main` calls `app.next_port()` without a check.
//! The tool leads with ``[CGP-E003] missing field `port` on `App` ``. Its tree passes through
//! `CopyField`'s `ValueGetter` and `UseContext`'s `FieldGetter` to the `[CGP-E110]` leaf, rather
//! than stopping at a `Copy` bound. The help says to add the field.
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
    pub host: String,
}
impl HasField<Symbol!("host")> for App {
    type Value = String;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("host")>,
    ) -> &Self::Value {
        &self.host
    }
}
impl HasFieldMut<Symbol!("host")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("host")>,
    ) -> &mut Self::Value {
        &mut self.host
    }
}
fn main() {
    let app = App {
        host: "localhost".to_owned(),
    };
    let _ = app.next_port();
}
