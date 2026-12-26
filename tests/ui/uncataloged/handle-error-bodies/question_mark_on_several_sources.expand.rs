#![feature(prelude_import)]
//! `?` on foreign errors in functions that declare another source, that source, or one on another
//! type.
//!
//! The help writes `.raise_error()?` where a bound by the trait that the function calls declares
//! the source, and names the type otherwise, as for `plain_declared`. It does not ask whose bound
//! it is, so it leaves the type out for `declared_on_other`, where `Other` can raise the source and
//! the context cannot. A source that is a type parameter keeps rustc's `E0277`, since the tool does
//! not read the type of the parameter `port`.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use core::num::ParseIntError;
use cgp::prelude::*;
///The trait for the `other_declared` operation.
pub trait OtherDeclared: HasErrorType {
    ///The `other_declared` operation.
    fn other_declared(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> OtherDeclared for __Context__
where
    Self: CanRaiseErrorWithContext<String>,
    Self: HasErrorType,
{
    fn other_declared(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
        Ok(raw.parse::<u16>()?)
    }
}
///The trait for the `plain_declared` operation.
pub trait PlainDeclared: HasErrorType {
    ///The `plain_declared` operation.
    fn plain_declared(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> PlainDeclared for __Context__
where
    Self: CanRaiseError<ParseIntError>,
    Self: HasErrorType,
{
    fn plain_declared(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
        Ok(raw.parse::<u16>()?)
    }
}
///The trait for the `declared_on_other` operation.
pub trait DeclaredOnOther<Other: CanRaiseErrorWithContext<ParseIntError>>: HasErrorType {
    ///The `declared_on_other` operation.
    fn declared_on_other(
        &self,
        _other: &Other,
        raw: &str,
    ) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__, Other: CanRaiseErrorWithContext<ParseIntError>> DeclaredOnOther<Other>
for __Context__
where
    Self: HasErrorType,
{
    fn declared_on_other(
        &self,
        _other: &Other,
        raw: &str,
    ) -> Result<u16, <Self as HasErrorType>::Error> {
        Ok(raw.parse::<u16>()?)
    }
}
///The trait for the `generic_source` operation.
pub trait GenericSource<Source>: HasErrorType {
    ///The `generic_source` operation.
    fn generic_source(
        &self,
        port: Result<u16, Source>,
    ) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__, Source> GenericSource<Source> for __Context__
where
    Self: CanRaiseErrorWithContext<Source>,
    Self: HasErrorType,
{
    fn generic_source(
        &self,
        port: Result<u16, Source>,
    ) -> Result<u16, <Self as HasErrorType>::Error> {
        Ok(port?)
    }
}
///The trait for the `borrowed_source` operation.
pub trait BorrowedSource: HasErrorType {
    ///The `borrowed_source` operation.
    fn borrowed_source(
        &self,
        port: Result<u16, &'static str>,
    ) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> BorrowedSource for __Context__
where
    Self: CanRaiseErrorWithContext<&'static str>,
    Self: HasErrorType,
{
    fn borrowed_source(
        &self,
        port: Result<u16, &'static str>,
    ) -> Result<u16, <Self as HasErrorType>::Error> {
        Ok(port?)
    }
}
fn main() {}
