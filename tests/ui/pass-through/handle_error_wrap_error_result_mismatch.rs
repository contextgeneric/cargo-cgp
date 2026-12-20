//! A `#[handle_error]` body that wraps the context's own error, then returns the wrong `Ok` type.
//!
//! `port` already holds the abstract `Error`, so `.wrap_error()` applies, but the function returns
//! `Result<u32, Error>` while the wrapped `Result` holds a `u16`. rustc reports `E0308` on the
//! expression, which is a plain type mismatch, so the tool keeps rustc's output unchanged.
//!
//! CGP error class: none; plain Rust the tool passes through.

use cgp::prelude::*;

#[cgp_fn]
#[handle_error]
pub fn widen_port(&self, port: Result<u16, Error>) -> Result<u32, Error> {
    port.wrap_error("widening the port")
}

fn main() {}
