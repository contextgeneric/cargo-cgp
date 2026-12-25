#![feature(prelude_import)]
//! A `.raise_error::<CodeError>()` whose type the function's body declares.
//!
//! Every pass reports `E0425` "cannot find type `CodeError` in this scope" on the turbofish, though
//! the function's body declares the type a few lines above it. `#[handle_error]` turns the
//! turbofish into the bound `Self: CanRaiseErrorWithContext<CodeError>` on the generated impl,
//! outside the body, where `CodeError` is out of scope. The output does not mention the bound, but
//! the caret on a turbofish in a `#[handle_error]` body is enough to find the cause. The fix
//! declares or imports the type at the module's level, and `#[handle_error]`'s reference records
//! the limitation among its known issues.
//!
//! CGP error class: out-of-scope generated name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/out-of-scope-generated-name.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
///The trait for the `check_code` operation.
pub trait CheckCode: HasErrorType {
    ///The `check_code` operation.
    fn check_code(&self, code: u32) -> Result<u32, <Self as HasErrorType>::Error>;
}
impl<__Context__> CheckCode for __Context__
where
    Self: CanRaiseErrorWithContext<CodeError>,
    Self: HasErrorType,
{
    fn check_code(&self, code: u32) -> Result<u32, <Self as HasErrorType>::Error> {
        struct CodeError(u32);
        #[automatically_derived]
        impl ::core::fmt::Debug for CodeError {
            #[inline]
            #[rustc_trivial_field_reads]
            fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
                ::core::fmt::Formatter::debug_struct_field1_finish(
                    f,
                    "CodeError",
                    &&self.0,
                )
            }
        }
        let result: Result<u32, CodeError> = if code == 0 {
            Ok(code)
        } else {
            Err(CodeError(code))
        };
        match result {
            ::core::result::Result::Ok(__value__) => {
                ::core::result::Result::Ok(__value__)
            }
            ::core::result::Result::Err(__error__) => {
                ::core::result::Result::Err(
                    <Self as CanRaiseErrorWithContext<
                        CodeError,
                    >>::raise_error_with_context(
                        ::core::borrow::Borrow::<Self>::borrow(&self),
                        __error__,
                    ),
                )
            }
        }
    }
}
fn main() {}
