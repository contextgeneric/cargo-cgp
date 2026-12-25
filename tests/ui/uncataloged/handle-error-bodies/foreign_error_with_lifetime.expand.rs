#![feature(prelude_import)]
//! The three mistakes of a `#[handle_error]` body on a foreign error that borrows from an argument.
//!
//! The help writes the type as `Misread<'_>`, whose `'_` is rejected at the call and in the
//! attribute. A lifetime that the function declares works in its place, and so does a bound over
//! every lifetime with an untyped `.raise_error()`. The tool does not find the source in such a
//! bound, so its help for `ask_declared` names the type too.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub struct Misread<'a>(pub &'a str);
pub fn read(raw: &str) -> Result<u16, Misread<'_>> {
    Err(Misread(raw))
}
///The trait for the `ask` operation.
pub trait Ask: HasErrorType {
    ///The `ask` operation.
    fn ask(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> Ask for __Context__
where
    Self: HasErrorType,
{
    fn ask(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
        Ok(read(raw)?)
    }
}
///The trait for the `ask_declared` operation.
pub trait AskDeclared: HasErrorType {
    ///The `ask_declared` operation.
    fn ask_declared(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> AskDeclared for __Context__
where
    Self: for<'a> CanRaiseErrorWithContext<Misread<'a>>,
    Self: HasErrorType,
{
    fn ask_declared(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
        Ok(read(raw)?)
    }
}
///The trait for the `raise` operation.
pub trait Raise: HasErrorType {
    ///The `raise` operation.
    fn raise(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> Raise for __Context__
where
    Self: HasErrorType,
{
    fn raise(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
        match read(raw) {
            ::core::result::Result::Ok(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            ::core::result::Result::Err(__error__) => {
                ::core::result::Result::Err(
                    <Self as CanRaiseErrorWithContext<
                        _,
                    >>::raise_error_with_context(
                        ::core::borrow::Borrow::<Self>::borrow(&self),
                        __error__,
                    ),
                )
            }
        }
    }
}
///The trait for the `wrap` operation.
pub trait Wrap: HasErrorType {
    ///The `wrap` operation.
    fn wrap(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> Wrap for __Context__
where
    Self: for<'__message> CanWrapErrorWithContext<FormattedArguments<'__message>>,
    Self: HasErrorType,
{
    fn wrap(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
        match read(raw) {
            ::core::result::Result::Ok(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            ::core::result::Result::Err(__error__) => {
                ::core::result::Result::Err(
                    <Self as CanWrapErrorWithContext<
                        _,
                    >>::wrap_error_with_context(
                        ::core::borrow::Borrow::<Self>::borrow(&self),
                        __error__,
                        FormattedArguments::new(format_args!("raw")),
                    ),
                )
            }
        }
    }
}
fn main() {}
