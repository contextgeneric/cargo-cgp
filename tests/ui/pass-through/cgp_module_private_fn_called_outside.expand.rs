#![feature(prelude_import)]
//! A `#[cgp_module]` function without `pub`, called from outside the module.
//!
//! A module's private functions become methods of a private trait. So `App { max: 3 }.limit()` from
//! outside the module fails with rustc's `E0599`, "no method named `limit` found". Its help says
//! that the trait that defines the method is implemented but not reachable. The fix makes the
//! function `pub`.
//!
//! CGP error class: none; plain Rust the tool passes through.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
mod limits {
    ///The trait for the `limits` module.
    pub trait Limits {}
    impl<__Context__> Limits for __Context__
    where
        CopyField: ValueGetter<Self, Symbol!("max"), Value = u32>,
    {}
    ///The private functions of the `limits` module.
    trait __LimitsPrivate: Limits {
        ///The `limit` operation.
        fn limit(&self) -> u32;
    }
    impl<__Context__> __LimitsPrivate for __Context__
    where
        CopyField: ValueGetter<Self, Symbol!("max"), Value = u32>,
    {
        fn limit(&self) -> u32 {
            let max: u32 = <CopyField as ValueGetter<
                Self,
                Symbol!("max"),
            >>::get_value(self, ::core::marker::PhantomData);
            max
        }
    }
}
pub use limits::*;
pub struct App {
    pub max: u32,
}
impl HasField<Symbol!("max")> for App {
    type Value = u32;
    fn get_field(
        &self,
        key: ::core::marker::PhantomData<Symbol!("max")>,
    ) -> &Self::Value {
        &self.max
    }
}
impl HasFieldMut<Symbol!("max")> for App {
    fn get_field_mut(
        &mut self,
        key: ::core::marker::PhantomData<Symbol!("max")>,
    ) -> &mut Self::Value {
        &mut self.max
    }
}
fn main() {
    let _ = App { max: 3 }.limit();
}
