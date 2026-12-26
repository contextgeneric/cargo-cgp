//! `?` on a foreign error in functions that write their `Result` through an associated type and
//! through a type alias, that return an open type, and that pin the error.
//!
//! The return type of `parse_projected` stands for a `Result` over the context's `Error`, and an
//! alias reads as its type, so both get a `[CGP-E080]`. So does `parse_pinned`, whose error is the
//! context's `String`, which `.raise_error()` gives too. A type that no bound settles takes no `?`,
//! which rustc's `E0277` on `parse_open` says.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.

//@quality: acceptable
//@codes: CGP-E080

use cgp::prelude::*;

pub struct Attempt<E>(pub E);

pub trait HasOutcome {
    type Outcome;
}

impl<E> HasOutcome for Attempt<E> {
    type Outcome = Result<u16, E>;
}

pub type PortResult<E> = Result<u16, E>;

#[cgp_fn]
#[handle_error]
pub fn parse_projected(&self, raw: &str) -> <Attempt<Error> as HasOutcome>::Outcome {
    Ok(raw.parse::<u16>()?)
}

#[cgp_fn]
#[handle_error]
pub fn parse_aliased(&self, raw: &str) -> PortResult<Error> {
    Ok(raw.parse::<u16>()?)
}

#[cgp_fn]
#[handle_error]
pub fn parse_open<Other: HasOutcome>(&self, raw: &str) -> Other::Outcome {
    raw.parse::<u16>()?;
    loop {}
}

#[cgp_fn]
#[handle_error]
#[use_type(HasErrorType.{Error = String})]
pub fn parse_pinned(&self, raw: &str) -> Result<u16, Error> {
    Ok(raw.parse::<u16>()?)
}

fn main() {}
