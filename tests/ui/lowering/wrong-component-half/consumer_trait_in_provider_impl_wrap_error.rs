//! A `#[cgp_impl]` header naming the consumer trait, over a body with a wrong `.wrap_error()`.
//!
//! The header makes the macro write an inside-out impl. rustc also rejects the body's
//! `.wrap_error()` with an `E0308`, whose note names the generated `__Context__`. The tool counts
//! that error among the consequences of the header, so `[CGP-E032]` stands alone. The body has a
//! mistake of its own, since `raw.parse::<u16>()` holds a `ParseIntError`. It shows as `[CGP-E082]`
//! once the header is fixed.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).

//@quality: acceptable
//@codes: CGP-E032

use cgp::prelude::*;

#[cgp_component(PortParser)]
#[use_type(HasErrorType.Error)]
pub trait CanParsePort {
    fn parse_port(&self, raw: &str) -> Result<u16, Error>;
}

#[cgp_impl(new ParseDecimalPort)]
#[handle_error]
impl CanParsePort {
    fn parse_port(&self, raw: &str) -> Result<u16, Error> {
        raw.parse::<u16>().wrap_error("parsing {raw}")
    }
}

fn main() {}
