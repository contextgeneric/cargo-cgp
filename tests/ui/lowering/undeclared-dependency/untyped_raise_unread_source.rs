//! An untyped `.raise_error()` whose receiver comes from a closure, in a `#[handle_error]` body
//! that declares no source type.
//!
//! The receiver is the result of calling the local closure `parse`. rustc reports `E0277`, the
//! trait bound `__Context__: CanRaiseErrorWithContext<_>` is not satisfied, and the tool passes it
//! through. The fix is `#[handle_error(ParseIntError)]` or `.raise_error::<ParseIntError>()`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md.

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_fn]
#[handle_error]
pub fn parse_level(&self, text: &str) -> Result<u32, Error> {
    let parse = |text: &str| text.parse::<u32>();
    parse(text).raise_error()
}

fn main() {}
