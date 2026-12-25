#![feature(prelude_import)]
//! `#[cgp_fn]` bodies that call `get_count` on different receivers.
//!
//! The tool reports `[CGP-E030]` for a `let` annotated `&Self`, and for each receiver without a
//! type that it can read off a signature: the result of a call, or a `let` that holds one. It does
//! not check that such a receiver is the context, so it also reports the calls on a `String` and on
//! a clone of the parameter `Value`, where `#[uses]` is not the fix. It leaves the `let` annotated
//! `&_`, although that one is the context, and the call on a `String` in a function that declares
//! `GetCount`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
///The trait for the `get_count` operation.
pub trait GetCount {
    ///The `get_count` operation.
    fn get_count(&self) -> u64;
}
impl<__Context__> GetCount for __Context__
where
    Self: HasField<Symbol!("count"), Value = u64>,
{
    fn get_count(&self) -> u64 {
        let count: &u64 = HasField::get_field(
            self,
            ::core::marker::PhantomData::<Symbol!("count")>,
        );
        *count
    }
}
///The trait for the `annotated` operation.
pub trait Annotated {
    ///The `annotated` operation.
    fn annotated(&self) -> u64;
}
impl<__Context__> Annotated for __Context__ {
    fn annotated(&self) -> u64 {
        let context: &Self = self;
        context.get_count()
    }
}
///The trait for the `inferred` operation.
pub trait Inferred {
    ///The `inferred` operation.
    fn inferred(&self) -> u64;
}
impl<__Context__> Inferred for __Context__ {
    fn inferred(&self) -> u64 {
        let context: &_ = self;
        context.get_count()
    }
}
///The trait for the `cloned` operation.
pub trait Cloned {
    ///The `cloned` operation.
    fn cloned(&self) -> u64;
}
impl<__Context__> Cloned for __Context__
where
    Self: Clone,
{
    fn cloned(&self) -> u64 {
        self.clone().get_count()
    }
}
///The trait for the `of_string` operation.
pub trait OfString {
    ///The `of_string` operation.
    fn of_string(&self) -> u64;
}
impl<__Context__> OfString for __Context__ {
    fn of_string(&self) -> u64 {
        String::new().get_count()
    }
}
///The trait for the `of_string_declared` operation.
pub trait OfStringDeclared {
    ///The `of_string_declared` operation.
    fn of_string_declared(&self) -> u64;
}
impl<__Context__> OfStringDeclared for __Context__
where
    Self: GetCount,
{
    fn of_string_declared(&self) -> u64 {
        String::new().get_count()
    }
}
///The trait for the `of_binding` operation.
pub trait OfBinding {
    ///The `of_binding` operation.
    fn of_binding(&self) -> u64;
}
impl<__Context__> OfBinding for __Context__ {
    fn of_binding(&self) -> u64 {
        let text = String::new();
        text.get_count()
    }
}
///The trait for the `of_value` operation.
pub trait OfValue<Value: Clone> {
    ///The `of_value` operation.
    fn of_value(&self, value: &Value) -> u64;
}
impl<__Context__, Value: Clone> OfValue<Value> for __Context__ {
    fn of_value(&self, value: &Value) -> u64 {
        value.clone().get_count()
    }
}
fn main() {}
