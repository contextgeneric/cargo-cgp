#![feature(prelude_import)]
//! A `?`, a raise, and a wrap on a foreign error in generic functions outside every impl.
//!
//! The functions name CGP's error traits, but no macro of CGP wrote them, so the tool keeps rustc's
//! errors.
//!
//! CGP error class: none; plain Rust the tool passes through.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub fn parse_port<Context: HasErrorType>(raw: &str) -> Result<u16, Context::Error> {
    let port = raw.parse::<u16>()?;
    Ok(port)
}
pub fn raise_port<Context: HasErrorType>(raw: &str) -> Result<u16, Context::Error> {
    raw.parse::<u16>().map_err(|error| <Context as CanRaiseError<_>>::raise_error(error))
}
pub fn wrap_port<Context: CanWrapError<String>>(
    raw: &str,
) -> Result<u16, Context::Error> {
    match raw.parse::<u16>() {
        Ok(port) => Ok(port),
        Err(error) => {
            Err(<Context as CanWrapError<String>>::wrap_error(error, String::new()))
        }
    }
}
fn main() {}
