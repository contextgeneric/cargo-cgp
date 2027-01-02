#![feature(prelude_import)]
//! A `type` statement on a wrong key, beside a call that needs the type.
//!
//! `use std::fmt::Error;` takes the place of the key's short name, so the statement binds nothing,
//! and `App` still lacks its error type where `load` is called.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use std::fmt::Error;
use cgp::prelude::*;
pub struct AppError;
#[automatically_derived]
impl ::core::fmt::Debug for AppError {
    #[inline]
    #[rustc_trivial_field_reads]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(f, "AppError")
    }
}
pub struct App;
impl DelegateComponent<Error> for App
where
    TypeKey<Error>: ::core::marker::Sized,
{
    type Delegate = UseType<AppError>;
}
impl<__Context__, __Params__: ?Sized> IsProviderFor<Error, __Context__, __Params__>
for App
where
    UseType<AppError>: IsProviderFor<Error, __Context__, __Params__>,
{}
///The trait for the `load` operation.
pub trait Load: HasErrorType {
    ///The `load` operation.
    fn load(&self) -> Result<(), <Self as HasErrorType>::Error>;
}
impl<__Context__> Load for __Context__
where
    Self: HasErrorType,
{
    fn load(&self) -> Result<(), <Self as HasErrorType>::Error> {
        Ok(())
    }
}
fn main() {
    let _ = App.load();
}
