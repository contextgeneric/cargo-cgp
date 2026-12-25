//! The three mistakes of a `#[handle_error]` body on a foreign error that borrows from an argument.
//!
//! The help writes the type as `Misread<'_>`, which compiles neither at the call nor in the
//! attribute. The way to raise such an error is a bound over every lifetime, as `ask_declared` has
//! it, and a `.raise_error()` without a type. The tool does not find the source in that bound, so
//! its help for `ask_declared` names the type too.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E080 CGP-E081 CGP-E082

use cgp::prelude::*;

pub struct Misread<'a>(pub &'a str);

pub fn read(raw: &str) -> Result<u16, Misread<'_>> {
    Err(Misread(raw))
}

#[cgp_fn]
#[handle_error]
pub fn ask(&self, raw: &str) -> Result<u16, Error> {
    Ok(read(raw)?)
}

#[cgp_fn]
#[handle_error]
pub fn ask_declared(&self, raw: &str) -> Result<u16, Error>
where
    Self: for<'a> CanRaiseErrorWithContext<Misread<'a>>,
{
    Ok(read(raw)?)
}

#[cgp_fn]
#[handle_error]
pub fn raise(&self, raw: &str) -> Result<u16, Error> {
    read(raw).raise_error()
}

#[cgp_fn]
#[handle_error]
pub fn wrap(&self, raw: &str) -> Result<u16, Error> {
    read(raw).wrap_error("raw")
}

fn main() {}
