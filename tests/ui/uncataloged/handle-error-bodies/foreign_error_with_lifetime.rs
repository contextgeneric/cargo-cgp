//! The three mistakes of a `#[handle_error]` body on a foreign error that borrows from an argument.
//!
//! The help writes the type as `Misread<'_>`, whose `'_` is rejected at the call and in the
//! attribute. A lifetime that the function declares works in its place, and so does a bound over
//! every lifetime with an untyped `.raise_error()`. The tool does not find the source in such a
//! bound, so its help for `ask_declared` names the type too.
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
