//! `?` on a foreign error in two `async` providers, and in a closure, an `async` block, and a
//! function with a concrete error.
//!
//! The tool words the one in `AskAnyPort` as `[CGP-E080]`. In `AskPort` the `?` is on an awaited
//! call, whose type the tool does not read, so rustc's `E0277` stays, which names no magic method.
//! It stays on the last three too, since a closure and a block return from there, and a concrete
//! error is plain Rust.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E080

use cgp::prelude::*;

pub async fn read_port(raw: &str) -> Result<u16, core::num::ParseIntError> {
    raw.parse()
}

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
        Ok(read_port(raw).await?)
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
