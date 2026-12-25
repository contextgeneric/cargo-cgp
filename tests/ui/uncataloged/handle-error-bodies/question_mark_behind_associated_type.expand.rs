#![feature(prelude_import)]
//! `?` on a foreign error in functions that write their `Result` through an associated type and
//! through a type alias.
//!
//! The return type of `parse_projected` stands for a `Result` over the context's `Error`. The tool
//! reads the type as the function writes it, which is no `Result`, and keeps rustc's `E0277`. An
//! alias reads as its type, so `parse_aliased` gets a `[CGP-E080]`.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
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
fn main() {}
