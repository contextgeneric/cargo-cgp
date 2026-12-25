//! `?` on a foreign error in functions that write their `Result` through an associated type and
//! through a type alias.
//!
//! The return type of `parse_projected` stands for a `Result` over the context's `Error`. The tool
//! reads the type as the function writes it, which is no `Result`, and keeps rustc's `E0277`. An
//! alias reads as its type, so `parse_aliased` gets a `[CGP-E080]`.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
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

fn main() {}
