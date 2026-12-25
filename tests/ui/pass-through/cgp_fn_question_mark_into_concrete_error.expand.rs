#![feature(prelude_import)]
//! A `#[cgp_fn]` body that applies `?` to a foreign error, in a function whose error is concrete.
//!
//! `parse_port` returns `Result<u16, String>`, and applies `?` to `parse::<u16>()`, whose
//! `ParseIntError` has no conversion into `String`. rustc reports `E0277`, "`?` couldn't convert
//! the error to `String`". The error is plain Rust, not the context's abstract `Error`, so the tool
//! keeps rustc's output unchanged.
//!
//! CGP error class: none; plain Rust the tool passes through.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
///The trait for the `parse_port` operation.
pub trait ParsePort {
    ///The `parse_port` operation.
    fn parse_port(&self, raw: &str) -> Result<u16, String>;
}
impl<__Context__> ParsePort for __Context__ {
    fn parse_port(&self, raw: &str) -> Result<u16, String> {
        let port = raw.parse::<u16>()?;
        Ok(port)
    }
}
fn main() {}
