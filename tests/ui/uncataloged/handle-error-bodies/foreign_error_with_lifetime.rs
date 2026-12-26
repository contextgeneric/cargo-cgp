//! The three mistakes of a `#[handle_error]` body on a foreign error that borrows from an argument.
//!
//! rustc rejects a type with a `'_` at the call and in the attribute. So each help calls the magic
//! method without a type and declares the bound over every lifetime. `ask_declared` has that bound
//! already, and its help is the call alone.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.

//@quality: acceptable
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
