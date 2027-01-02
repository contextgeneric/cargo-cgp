#![feature(prelude_import)]
//! A `#[cgp_fn]` method called on a literal of a generic context whose parameter has a default,
//! on a context that lacks the field the method reads.
//!
//! `App<T = u32>` declares a default, and `main` calls `App { value: 1_u64 }.next_port()`. The
//! literal's path writes no argument, so typeck infers `T` from the field's value, not from the
//! default. The call-site anchor does the same and types the receiver as `App<u64>`. `next_port`
//! reads `#[implicit] port: u16`, which `App<u64>` lacks. The block leads with
//! ``[CGP-E003] missing field `port` on `App<u64>` ``.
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
pub struct App<T = u32> {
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
    let _ = App { value: 1_u64 }.next_port();
}
