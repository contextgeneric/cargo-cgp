#![feature(prelude_import)]
//! An untyped `.raise_and_wrap_error()` in a `#[handle_error]` body, whose source nothing declares.
//!
//! The magic method raises its source inside the call that wraps it, so the caret is on the `.`.
//! The `[CGP-E081]` names `.raise_and_wrap_error()`, and its help types that call, which keeps the
//! message.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
///The trait for the `parse_port` operation.
pub trait ParsePort: HasErrorType {
    ///The `parse_port` operation.
    fn parse_port(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error>;
}
impl<__Context__> ParsePort for __Context__
where
    Self: for<'__message> CanWrapErrorWithContext<FormattedArguments<'__message>>,
    Self: HasErrorType,
{
    fn parse_port(&self, raw: &str) -> Result<u16, <Self as HasErrorType>::Error> {
        match raw.parse::<u16>() {
            ::core::result::Result::Ok(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            ::core::result::Result::Err(__error__) => {
                ::core::result::Result::Err(
                    <Self as CanWrapErrorWithContext<
                        _,
                    >>::wrap_error_with_context(
                        ::core::borrow::Borrow::<Self>::borrow(&self),
                        <Self as CanRaiseErrorWithContext<
                            _,
                        >>::raise_error_with_context(
                            ::core::borrow::Borrow::<Self>::borrow(&self),
                            __error__,
                        ),
                        FormattedArguments::new(format_args!("port")),
                    ),
                )
            }
        }
    }
}
fn main() {}
