//! Two calls of a macro that writes functions with the mistakes of a `#[handle_error]` body.
//!
//! Both functions of a kind stand at one place, in the macro's definition, and the tool reads the
//! first. So the errors on the `f64` functions name `ParseIntError` and `port_raise`, which belong
//! to the `u16` ones.
//!
//! CGP error class: none yet; a mistake in a `#[handle_error]` body.
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E080 CGP-E081 CGP-E082
//@varies-under-threads: two errors at one place differ only in the macro call that wrote them

use cgp::prelude::*;

macro_rules! parsers {
    ($question:ident, $raise:ident, $wrap:ident, $ty:ty) => {
        #[cgp_fn]
        #[handle_error]
        pub fn $question(&self, raw: &str) -> Result<$ty, Error> {
            Ok(raw.parse::<$ty>()?)
        }

        #[cgp_fn]
        #[handle_error]
        pub fn $raise(&self, raw: &str) -> Result<$ty, Error> {
            raw.parse::<$ty>().raise_error()
        }

        #[cgp_fn]
        #[handle_error]
        pub fn $wrap(&self, raw: &str) -> Result<$ty, Error> {
            raw.parse::<$ty>().wrap_error("parsing")
        }
    };
}

parsers!(port_question, port_raise, port_wrap, u16);
parsers!(scale_question, scale_raise, scale_wrap, f64);

fn main() {}
