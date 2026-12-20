//! An untyped `.raise_error()` whose receiver comes from a closure, in a `#[handle_error]` body
//! that declares no source type.
//!
//! The receiver is the result of calling the local closure `parse`. rustc reports `E0277`, the
//! trait bound `__Context__: CanRaiseErrorWithContext<_>` is not satisfied. The tool rewords it as
//! `[CGP-E081]`, and since it does not read the closure call's type, its help writes the source as
//! `E`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E081

use cgp::prelude::*;

#[cgp_fn]
#[handle_error]
pub fn parse_level(&self, text: &str) -> Result<u32, Error> {
    let parse = |text: &str| text.parse::<u32>();
    parse(text).raise_error()
}

fn main() {}
