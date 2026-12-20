#![feature(prelude_import)]
//! A `#[handle_error]` function whose return type names a concrete error instead of `Error`.
//!
//! `check_code` returns `Result<u32, String>`, while `raise_error!` gives the context's abstract
//! `Error`, so rustc reports `E0308`, "expected `String`, found associated type", and the tool
//! passes it through. The fix returns `Result<u32, Error>`, or pins the type with
//! `#[use_type(HasErrorType.{Error = String})]`.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
///The trait for the `check_code` operation.
pub trait CheckCode: HasErrorType {
    ///The `check_code` operation.
    fn check_code(&self, code: u32) -> Result<u32, String>;
}
impl<__Context__> CheckCode for __Context__
where
    Self: for<'__message> CanRaiseErrorWithContext<FormattedArguments<'__message>>,
    Self: HasErrorType,
{
    fn check_code(&self, code: u32) -> Result<u32, String> {
        if code == 0 {
            Ok(code)
        } else {
            Err(
                <Self as CanRaiseErrorWithContext<
                    _,
                >>::raise_error_with_context(
                    ::core::borrow::Borrow::<Self>::borrow(&self),
                    FormattedArguments::new(format_args!("code {0}", code)),
                ),
            )
        }
    }
}
fn main() {}
