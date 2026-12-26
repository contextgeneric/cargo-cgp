//! Errors that borrow from an argument, in functions with and without a receiver, in providers, and
//! in a module, and two errors that borrow nothing.
//!
//! Each help declares the borrowed type for every lifetime, by the trait with a context for a
//! function with a receiver and by the plain one otherwise. The tool does not tell a `&'static str`
//! from another `&str`, and the bound over every lifetime holds for both. The type of `ask_boxed`
//! is named at the call.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.

//@quality: acceptable
//@codes: CGP-E080 CGP-E081 CGP-E082

use core::error::Error as StdError;

use cgp::prelude::*;

pub struct Misread<'a, 'b>(pub &'a str, pub &'b str);

pub fn read<'a, 'b>(raw: &'a str, name: &'b str) -> Result<u16, Misread<'a, 'b>> {
    Err(Misread(raw, name))
}

pub fn echo(raw: &str) -> Result<u16, &str> {
    Err(raw)
}

pub fn fixed(_raw: &str) -> Result<u16, &'static str> {
    Err("fixed")
}

pub fn boxed(_raw: &str) -> Result<u16, Box<dyn StdError>> {
    Err("boxed".into())
}

#[cgp_component(PortParser)]
#[use_type(HasErrorType.Error)]
pub trait CanParsePort {
    fn parse_port(&self, raw: &str) -> Result<u16, Error>;

    fn parse_plain(raw: &str) -> Result<u16, Error>;
}

#[cgp_impl(new AskPort)]
#[handle_error]
impl PortParser {
    fn parse_port(&self, raw: &str) -> Result<u16, Error> {
        Ok(read(raw, "port")?)
    }

    fn parse_plain(raw: &str) -> Result<u16, Error> {
        echo(raw).wrap_error("plain")
    }
}

#[cgp_module]
#[handle_error]
pub mod ports {
    use super::echo;

    pub fn ask_in_module(&self, raw: &str) -> Result<u16, Error> {
        Ok(echo(raw)?)
    }

    pub fn raise_in_module(raw: &str) -> Result<u16, Error> {
        echo(raw).raise_error()
    }
}

#[cgp_fn]
#[handle_error]
pub fn ask_static(&self, raw: &str) -> Result<u16, Error> {
    Ok(fixed(raw)?)
}

#[cgp_fn]
#[handle_error]
pub fn ask_boxed(&self, raw: &str) -> Result<u16, Error> {
    Ok(boxed(raw)?)
}

fn main() {}
