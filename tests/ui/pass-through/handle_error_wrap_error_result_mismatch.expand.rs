#![feature(prelude_import)]
//! A `#[handle_error]` body that wraps the context's own error, then returns the wrong `Ok` type.
//!
//! `port` already holds the abstract `Error`, so `.wrap_error()` applies, but the function returns
//! `Result<u32, Error>` while the wrapped `Result` holds a `u16`. rustc reports `E0308` on the
//! expression, which is a plain type mismatch, so the tool keeps rustc's output unchanged.
//!
//! CGP error class: none; plain Rust the tool passes through.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
///The trait for the `widen_port` operation.
pub trait WidenPort: HasErrorType {
    ///The `widen_port` operation.
    fn widen_port(
        &self,
        port: Result<u16, <Self as HasErrorType>::Error>,
    ) -> Result<u32, <Self as HasErrorType>::Error>;
}
impl<__Context__> WidenPort for __Context__
where
    Self: for<'__message> CanWrapErrorWithContext<FormattedArguments<'__message>>,
    Self: HasErrorType,
{
    fn widen_port(
        &self,
        port: Result<u16, <Self as HasErrorType>::Error>,
    ) -> Result<u32, <Self as HasErrorType>::Error> {
        match port {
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
                        FormattedArguments::new(format_args!("widening the port")),
                    ),
                )
            }
        }
    }
}
fn main() {}
