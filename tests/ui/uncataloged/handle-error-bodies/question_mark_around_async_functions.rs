//! `?` on a foreign error in an `async` provider, and in a closure, an `async` block, and a
//! function with a concrete error.
//!
//! `#[cgp_impl]` keeps the body of `parse_port` in an `async` function. rustc's `E0277` stays on
//! every `?` here, also on that one, which `.raise_error()` would fix. A `?` in a closure or a
//! block returns from there.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[async_trait]
#[cgp_component(PortParser)]
#[use_type(HasErrorType.Error)]
pub trait CanParsePort {
    async fn parse_port(&self, raw: &str) -> Result<u16, Error>;
}

#[cgp_impl(new AskPort)]
#[handle_error]
impl PortParser {
    async fn parse_port(&self, raw: &str) -> Result<u16, Error> {
        let parsed = async { raw.parse::<u16>() };
        Ok(parsed.await?)
    }
}

#[cgp_impl(new AskAnyPort)]
#[handle_error(core::num::ParseIntError)]
impl PortParser {
    async fn parse_port(&self, raw: &str) -> Result<u16, Error> {
        Ok(raw.parse::<u16>()?)
    }
}

#[async_trait]
#[cgp_fn]
#[handle_error]
pub async fn parse_in_block(&self, raw: &str) -> Result<u16, Error> {
    async { Ok::<u16, Error>(raw.parse::<u16>()?) }.await
}

#[async_trait]
#[cgp_fn]
#[handle_error]
pub async fn parse_in_closure(&self, raw: &str) -> Result<u16, Error> {
    let parse = |raw: &str| -> Result<u16, Error> { Ok(raw.parse::<u16>()?) };
    parse(raw)
}

#[async_trait]
#[cgp_fn]
pub async fn parse_concrete(&self, raw: &str) -> Result<u16, String> {
    Ok(raw.parse::<u16>()?)
}

fn main() {}
