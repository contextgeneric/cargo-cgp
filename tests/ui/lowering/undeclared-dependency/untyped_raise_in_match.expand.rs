#![feature(prelude_import)]
//! Untyped `.raise_error()` calls in the arms of a `match` that the program writes.
//!
//! The tool reads the source from the first `match` that overlaps the call, which is the program's
//! and not the magic method's. In `parse_port` that one is on an `Option`, so the help writes `E`.
//! In `parse_checked` it is on a `Result<&str, String>`, so the help names `String`, where the call
//! raises a `ParseIntError`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
///The trait for the `parse_port` operation.
pub trait ParsePort: HasErrorType {
    ///The `parse_port` operation.
    fn parse_port(
        &self,
        raw: Option<&str>,
    ) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> ParsePort for __Context__
where
    Self: HasErrorType,
{
    fn parse_port(
        &self,
        raw: Option<&str>,
    ) -> Result<u16, <Self as HasErrorType>::Error> {
        match raw {
            Some(raw) => {
                match raw.parse::<u16>() {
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
            None => Ok(0),
        }
    }
}
///The trait for the `parse_checked` operation.
pub trait ParseChecked: HasErrorType {
    ///The `parse_checked` operation.
    fn parse_checked(
        &self,
        raw: Result<&str, String>,
    ) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> ParseChecked for __Context__
where
    Self: HasErrorType,
{
    fn parse_checked(
        &self,
        raw: Result<&str, String>,
    ) -> Result<u16, <Self as HasErrorType>::Error> {
        match raw {
            Ok(raw) => {
                match raw.parse::<u16>() {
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
            Err(_) => Ok(0),
        }
    }
}
fn main() {}
