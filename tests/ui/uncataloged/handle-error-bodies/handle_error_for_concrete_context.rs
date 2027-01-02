//! An untyped `.raise_error()` and a `.wrap_error()` on a foreign error, in providers for a
//! concrete context.
//!
//! For a `?`, the tool asks that the function returns the abstract `Error` of a type parameter, so
//! `question_mark_in_providers_with_named_contexts` keeps rustc's error for `App`. It does not ask
//! so here. The `[CGP-E082]` therefore speaks of an abstract `Error`, which is a `String` in `App`.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E081 CGP-E082

use cgp::prelude::*;

#[cgp_component(PortParser)]
#[use_type(HasErrorType.Error)]
pub trait CanParsePort {
    fn parse_port(&self, raw: &str) -> Result<u16, Error>;
}

pub struct App;

impl HasErrorType for App {
    type Error = String;
}

#[cgp_impl(new ParsePort)]
#[handle_error]
impl PortParser for App {
    fn parse_port(&self, raw: &str) -> Result<u16, Error> {
        raw.parse::<u16>().raise_error()
    }
}

#[cgp_impl(new WrapPort)]
#[handle_error]
impl PortParser for App {
    fn parse_port(&self, raw: &str) -> Result<u16, Error> {
        raw.parse::<u16>().wrap_error("port")
    }
}

fn main() {}
