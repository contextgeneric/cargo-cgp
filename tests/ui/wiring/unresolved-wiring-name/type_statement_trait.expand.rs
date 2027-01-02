#![feature(prelude_import)]
//! A trait in a `type` statement, where the key of an abstract type belongs.
//!
//! `App` imports the trait `std::error::Error` in place of the short name of the error type's key,
//! and `Other` names the consumer trait `HasErrorType` itself.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use std::error::Error;
use cgp::prelude::*;
pub struct AppError;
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
pub struct Other;
impl DelegateComponent<HasErrorType> for Other
where
    TypeKey<HasErrorType>: ::core::marker::Sized,
{
    type Delegate = UseType<AppError>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<HasErrorType, __Context__, __Params__> for Other
where
    UseType<AppError>: IsProviderFor<HasErrorType, __Context__, __Params__>,
{}
fn main() {}
