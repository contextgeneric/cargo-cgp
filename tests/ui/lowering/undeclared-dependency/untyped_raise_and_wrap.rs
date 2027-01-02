//! An untyped `.raise_and_wrap_error()` in a `#[handle_error]` body, whose source nothing declares.
//!
//! The magic method raises its source inside the call that wraps it, so the caret is on the `.`.
//! The `[CGP-E081]` names `.raise_and_wrap_error()`, and its help types that call, which keeps the
//! message.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E081

use cgp::prelude::*;

#[cgp_fn]
#[handle_error]
pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
    raw.parse::<u16>().raise_and_wrap_error("port")
}

fn main() {}
