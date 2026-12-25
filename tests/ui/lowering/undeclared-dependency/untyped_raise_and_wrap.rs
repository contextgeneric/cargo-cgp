//! An untyped `.raise_and_wrap_error()` in a `#[handle_error]` body, whose source nothing declares.
//!
//! The magic method raises its source with the same call as `.raise_error()`, so the tool reports
//! it as one. Neither the `[CGP-E081]` nor its help names `.raise_and_wrap_error()`, and typing the
//! call as the help writes it would lose the message. The caret is on the `.`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E081

use cgp::prelude::*;

#[cgp_fn]
#[handle_error]
pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
    raw.parse::<u16>().raise_and_wrap_error("port")
}

fn main() {}
