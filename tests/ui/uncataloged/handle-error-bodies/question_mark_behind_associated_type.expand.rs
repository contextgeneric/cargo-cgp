#![feature(prelude_import)]
//! `?` on a foreign error in functions that write their `Result` through an associated type and
//! through a type alias, that return an open type, and that pin the error.
//!
//! The return type of `parse_projected` stands for a `Result` over the context's `Error`, and an
//! alias reads as its type, so both get a `[CGP-E080]`. So does `parse_pinned`, whose error is the
//! context's `String`, which `.raise_error()` gives too. A type that no bound settles takes no `?`,
//! which rustc's `E0277` on `parse_open` says.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub struct Attempt<E>(pub E);
pub trait HasOutcome {
    type Outcome;
}
impl<E> HasOutcome for Attempt<E> {
    type Outcome = Result<u16, E>;
}
pub type PortResult<E> = Result<u16, E>;
///The trait for the `parse_projected` operation.
pub trait ParseProjected: HasErrorType {
    ///The `parse_projected` operation.
    fn parse_projected(
        &self,
        raw: &str,
    ) -> <Attempt<<Self as HasErrorType>::Error> as HasOutcome>::Outcome;
}
impl<__Context__> ParseProjected for __Context__
where
    Self: HasErrorType,
{
    fn parse_projected(
        &self,
        raw: &str,
    ) -> <Attempt<<Self as HasErrorType>::Error> as HasOutcome>::Outcome {
        Ok(raw.parse::<u16>()?)
    }
}
///The trait for the `parse_aliased` operation.
pub trait ParseAliased: HasErrorType {
    ///The `parse_aliased` operation.
    fn parse_aliased(&self, raw: &str) -> PortResult<<Self as HasErrorType>::Error>;
}
impl<__Context__> ParseAliased for __Context__
where
    Self: HasErrorType,
{
    fn parse_aliased(&self, raw: &str) -> PortResult<<Self as HasErrorType>::Error> {
        Ok(raw.parse::<u16>()?)
    }
}
///The trait for the `parse_open` operation.
pub trait ParseOpen<Other: HasOutcome>: HasErrorType {
    ///The `parse_open` operation.
    fn parse_open(&self, raw: &str) -> Other::Outcome;
}
impl<__Context__, Other: HasOutcome> ParseOpen<Other> for __Context__
where
    Self: HasErrorType,
{
    fn parse_open(&self, raw: &str) -> Other::Outcome {
        raw.parse::<u16>()?;
        loop {}
    }
}
///The trait for the `parse_pinned` operation.
pub trait ParsePinned: HasErrorType {
    ///The `parse_pinned` operation.
    fn parse_pinned(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> ParsePinned for __Context__
where
    Self: HasErrorType<Error = String>,
{
    fn parse_pinned(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
        Ok(raw.parse::<u16>()?)
    }
}
fn main() {}
