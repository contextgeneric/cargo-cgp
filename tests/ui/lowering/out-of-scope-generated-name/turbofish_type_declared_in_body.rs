//! A `.raise_error::<CodeError>()` whose type the function's body declares.
//!
//! `#[handle_error]` turns the turbofish into the bound `Self: CanRaiseError<CodeError>` on the
//! generated impl, outside the function's body, where the body's `CodeError` is out of scope. Every
//! pass reports `E0425` "cannot find type `CodeError` in this scope" on the turbofish, though the
//! user's code declares the type a few lines above it, and the output never says the type is named
//! in a bound, though the caret on a turbofish in a `#[handle_error]` body is enough to tell. The
//! fix declares or imports the type at the module's level. `#[handle_error]`'s reference records the
//! limitation among its known issues.
//!
//! CGP error class: out-of-scope generated name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/out-of-scope-generated-name.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_fn]
#[handle_error]
pub fn check_code(&self, code: u32) -> Result<u32, Error> {
    #[derive(Debug)]
    struct CodeError(u32);

    let result: Result<u32, CodeError> = if code == 0 {
        Ok(code)
    } else {
        Err(CodeError(code))
    };
    result.raise_error::<CodeError>()
}

fn main() {}
