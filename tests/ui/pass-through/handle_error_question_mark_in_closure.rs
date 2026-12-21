//! `?` on a foreign error inside a closure in a `#[handle_error]` body.
//!
//! The closure in `parse_all` returns `Result<u16, Error>` and applies `?` to a
//! `Result<u16, ParseIntError>`. rustc reports `E0277`, "`?` couldn't convert the error to
//! `<__Context__ as HasErrorType>::Error`". The `?` returns from the closure, whose signature the
//! tool does not read. The tool therefore keeps rustc's error.

use core::num::ParseIntError;

use cgp::prelude::*;

#[cgp_fn]
#[handle_error(ParseIntError)]
pub fn parse_all(&self, raws: &[&str]) -> Result<Vec<u16>, Error> {
    raws.iter()
        .map(|raw| -> Result<u16, Error> { Ok(raw.parse::<u16>()?) })
        .collect()
}

fn main() {}
