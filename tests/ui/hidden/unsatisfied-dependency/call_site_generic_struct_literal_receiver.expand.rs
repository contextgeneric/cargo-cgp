#![feature(prelude_import)]
//! A `#[cgp_fn]` method called on a literal of a generic context whose path writes no arguments,
//! on a context that lacks the field the method reads.
//!
//! `main` calls `App { value: 1_u32 }.next_port()`. The literal's path leaves `App`'s parameter
//! out, so the call-site anchor takes it from the field's value and types the receiver as
//! `App<u32>`. `next_port` reads `#[implicit] port: u16`, which `App<u32>` lacks. The block
//! leads with ``[CGP-E003] missing field `port` on `App<u32>` ``.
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
pub struct App<T> {
    pub value: T,
}
impl<T> HasField<Symbol!("value")> for App<T> {
    type Value = T;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("value")>,
    ) -> &Self::Value {
        &self.value
    }
}
impl<T> HasFieldMut<Symbol!("value")> for App<T> {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("value")>,
    ) -> &mut Self::Value {
        &mut self.value
    }
}
fn main() {
    let _ = App { value: 1_u32 }.next_port();
}
